//! Open-Meteo access (02 5.6, 5.6a). Nothing is stored. The location is always a [`ViewableStation`]'s own rounded
//! coordinates. Hosts are constants; no API key is ever sent.

use std::future::Future;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Duration, NaiveDate, Utc};
use famweather_core::clock::Clock;
use tokio::sync::Semaphore;

use crate::access::ViewableStation;

pub mod accumulation;
pub mod cache;
pub mod changes;
mod client;
pub mod percentiles;
mod replay;

pub use cache::Cached;
pub use client::{parse_ensemble, parse_forecast, parse_previous_runs, LiveOpenMeteo};
pub use replay::ReplayOpenMeteo;

pub const FORECAST_HOST: &str = "https://api.open-meteo.com/v1/forecast";
pub const ENSEMBLE_HOST: &str = "https://ensemble-api.open-meteo.com/v1/ensemble";
pub const PREVIOUS_RUNS_HOST: &str = "https://previous-runs-api.open-meteo.com/v1/forecast";

pub const FORECAST_TTL: Duration = Duration::minutes(30);
pub const FORECAST_STALE_MAX: Duration = Duration::hours(6);
pub const CHANGES_TTL: Duration = Duration::hours(2);
pub const CHANGES_STALE_MAX: Duration = Duration::hours(24);
pub const MAX_CONCURRENT_CALLS: usize = 3;
pub const CALLS_PER_MINUTE: u32 = 60;
pub const ENSEMBLE_MEMBERS: usize = 51;

/// The model behind the deterministic forecast and the previous runs (02 5.6). The ensemble is always ECMWF.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ForecastModel {
    Nbm,
    #[default]
    Gfs,
    Ecmwf,
    Gem,
}

impl ForecastModel {
    /// The short id of the `model` query parameter.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "nbm" => Some(Self::Nbm),
            "gfs" => Some(Self::Gfs),
            "ecmwf" => Some(Self::Ecmwf),
            "gem" => Some(Self::Gem),
            _ => None,
        }
    }

    /// Open-Meteo's name, sent as `models=` and reported in the response.
    pub fn upstream_name(self) -> &'static str {
        match self {
            Self::Nbm => "ncep_nbm_conus",
            Self::Gfs => "gfs_seamless",
            Self::Ecmwf => "ecmwf_ifs",
            Self::Gem => "gem_seamless",
        }
    }
}

/// The deterministic request's variables (02 5.6, proposal 07 section 3). The recorder reads these
/// same lists, so the committed fixtures always carry what the parser needs.
pub const FORECAST_HOURLY: &str = "temperature_2m,precipitation,precipitation_probability,apparent_temperature,\
    dew_point_2m,cloud_cover,relative_humidity_2m,pressure_msl,wind_speed_10m,wind_direction_10m,wind_gusts_10m,\
    weather_code,snowfall";
pub const FORECAST_DAILY: &str = "temperature_2m_max,temperature_2m_min,precipitation_sum,\
    precipitation_probability_max,sunrise,sunset,weather_code,snowfall_sum";
/// The ensemble request's variables; the recorder reads the same list.
pub const ENSEMBLE_HOURLY: &str = "temperature_2m,precipitation,wind_speed_10m";
/// Wind is requested in mph (the API default is km/h). Pressure has no unit option: it is converted in the API.
pub const FORECAST_WIND_SPEED_UNIT: &str = "mph";

/// First day the Previous Runs archive has day-1 values, and the first day with probability (02 5.6a).
pub const PREVIOUS_RUNS_FIRST_DAY: (i32, u32, u32) = (2024, 1, 25);
pub const PROBABILITY_FIRST_DAY: (i32, u32, u32) = (2024, 10, 18);

/// What a failed upstream call may say: no URL, no body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum OmError {
    #[error("open-meteo busy")]
    Busy { retry_after: u64 },
    #[error("open-meteo unavailable")]
    Unavailable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DailyRaw {
    pub date: NaiveDate,
    pub tmax: Option<f64>,
    pub tmin: Option<f64>,
    pub precip: Option<f64>,
    pub prob_max: Option<f64>,
    pub weather_code: Option<f64>,
    /// Inches of snow (not liquid).
    pub snow: Option<f64>,
    /// UTC instants, converted from the station's local wall-clock times in the parser.
    pub sunrise: Option<DateTime<Utc>>,
    pub sunset: Option<DateTime<Utc>>,
}

/// Hourly columns are parallel to `times`. Units are the API's requested units, except pressure, which the parser
/// converts from hPa to inHg (`pressure_inhg`).
#[derive(Debug, Clone)]
pub struct ForecastRaw {
    pub times: Vec<DateTime<Utc>>,
    pub temp: Vec<Option<f64>>,
    pub precip: Vec<Option<f64>>,
    pub prob: Vec<Option<f64>>,
    pub apparent_f: Vec<Option<f64>>,
    pub dew_point_f: Vec<Option<f64>>,
    pub cloud_pct: Vec<Option<f64>>,
    pub humidity_pct: Vec<Option<f64>>,
    pub pressure_inhg: Vec<Option<f64>>,
    pub wind_mph: Vec<Option<f64>>,
    pub wind_dir_deg: Vec<Option<f64>>,
    pub gust_mph: Vec<Option<f64>>,
    pub weather_code: Vec<Option<f64>>,
    /// Inches of snow (not liquid).
    pub snow_in: Vec<Option<f64>>,
    pub daily: Vec<DailyRaw>,
}

#[derive(Debug, Clone)]
pub struct EnsembleRaw {
    pub times: Vec<DateTime<Utc>>,
    /// One series per member (control first).
    pub temp: Vec<Vec<Option<f64>>>,
    pub precip: Vec<Vec<Option<f64>>>,
    /// mph. Empty unless every member is present.
    pub wind: Vec<Vec<Option<f64>>>,
}

/// Index = lead in days (0 = latest run).
#[derive(Debug, Clone)]
pub struct PrevRunsRaw {
    pub times: Vec<DateTime<Utc>>,
    pub temp: Vec<Vec<Option<f64>>>,
    pub precip: Vec<Vec<Option<f64>>>,
    pub prob: Vec<Vec<Option<f64>>>,
}

#[async_trait]
pub trait OpenMeteoApi: Send + Sync {
    async fn forecast(
        &self,
        loc: &ViewableStation,
        model: ForecastModel,
    ) -> Result<ForecastRaw, OmError>;
    async fn ensemble(&self, loc: &ViewableStation) -> Result<EnsembleRaw, OmError>;
    /// Hourly previous-runs data for the padded local-date window `from..=to`.
    async fn previous_runs(
        &self,
        loc: &ViewableStation,
        model: ForecastModel,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<PrevRunsRaw, OmError>;
}

/// In-process token bucket (60 calls a minute). No waiting: an empty bucket is `Busy`.
struct Bucket {
    state: Mutex<(f64, DateTime<Utc>)>,
    per_minute: f64,
    clock: Arc<dyn Clock>,
}

impl Bucket {
    fn new(per_minute: u32, clock: Arc<dyn Clock>) -> Self {
        let now = clock.now();
        Self {
            state: Mutex::new((f64::from(per_minute), now)),
            per_minute: f64::from(per_minute),
            clock,
        }
    }

    fn take(&self) -> Result<(), u64> {
        let now = self.clock.now();
        let mut g = self.state.lock().unwrap_or_else(|p| p.into_inner());
        let elapsed = (now - g.1).num_milliseconds().max(0) as f64 / 1000.0;
        g.0 = (g.0 + elapsed * self.per_minute / 60.0).min(self.per_minute);
        g.1 = now;
        if g.0 >= 1.0 {
            g.0 -= 1.0;
            Ok(())
        } else {
            Err((((1.0 - g.0) * 60.0 / self.per_minute).ceil() as u64).max(1))
        }
    }
}

type Key = (i64, i64);
type ChangesKey = (i64, i64, ForecastModel, NaiveDate, NaiveDate);

fn key(loc: &ViewableStation) -> Key {
    (
        (loc.lat() * 100.0).round() as i64,
        (loc.lon() * 100.0).round() as i64,
    )
}

/// Cache, single flight, concurrency cap and call budget in front of an [`OpenMeteoApi`].
pub struct OpenMeteo {
    api: Arc<dyn OpenMeteoApi>,
    forecasts: cache::TtlCache<(Key, ForecastModel), ForecastRaw>,
    ensembles: cache::TtlCache<Key, EnsembleRaw>,
    changes: cache::TtlCache<ChangesKey, PrevRunsRaw>,
    permits: Semaphore,
    bucket: Bucket,
}

impl OpenMeteo {
    pub fn new(api: Arc<dyn OpenMeteoApi>, clock: Arc<dyn Clock>) -> Self {
        Self::with_limits(api, clock, MAX_CONCURRENT_CALLS, CALLS_PER_MINUTE)
    }

    pub fn with_limits(
        api: Arc<dyn OpenMeteoApi>,
        clock: Arc<dyn Clock>,
        concurrency: usize,
        per_minute: u32,
    ) -> Self {
        Self {
            api,
            forecasts: cache::TtlCache::new(FORECAST_TTL, FORECAST_STALE_MAX, 64, clock.clone()),
            ensembles: cache::TtlCache::new(FORECAST_TTL, FORECAST_STALE_MAX, 64, clock.clone()),
            changes: cache::TtlCache::new(CHANGES_TTL, CHANGES_STALE_MAX, 128, clock.clone()),
            permits: Semaphore::new(concurrency),
            bucket: Bucket::new(per_minute, clock),
        }
    }

    async fn upstream<T>(
        &self,
        fut: impl Future<Output = Result<T, OmError>>,
    ) -> Result<T, OmError> {
        self.bucket
            .take()
            .map_err(|retry_after| OmError::Busy { retry_after })?;
        let _permit = self
            .permits
            .acquire()
            .await
            .map_err(|_| OmError::Unavailable)?;
        fut.await
    }

    pub async fn forecast(
        &self,
        loc: &ViewableStation,
        model: ForecastModel,
    ) -> Result<Cached<ForecastRaw>, OmError> {
        self.forecasts
            .get((key(loc), model), || {
                self.upstream(self.api.forecast(loc, model))
            })
            .await
    }

    pub async fn ensemble(&self, loc: &ViewableStation) -> Result<Cached<EnsembleRaw>, OmError> {
        self.ensembles
            .get(key(loc), || self.upstream(self.api.ensemble(loc)))
            .await
    }

    pub async fn previous_runs(
        &self,
        loc: &ViewableStation,
        model: ForecastModel,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Cached<PrevRunsRaw>, OmError> {
        let (a, b) = key(loc);
        self.changes
            .get((a, b, model, from, to), || {
                self.upstream(self.api.previous_runs(
                    loc,
                    model,
                    from - Duration::days(1),
                    to + Duration::days(1),
                ))
            })
            .await
    }
}
