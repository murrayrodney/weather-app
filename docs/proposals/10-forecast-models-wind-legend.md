# Proposal 10: range colours, clickable legends, forecast-change layout

Status: section 1 is built on branch `forecast-legend-colors`; section 2 is not built. Scope cut on 2026-12-28: Rodney found the precipitation, wind and forecast-change charts on the station page, so the dashboard stays as it is.

## 1. This PR (web only)

No API or database changes.

**A. Range colours.** For dark mode. The one light-mode change is the daily rain range bar, noted below.
- Every range band (temperature, accumulated, daily high and low, year-to-date) gets a 1 px edge in a new line token, `--c-band-edge` (dark `#5a78a8`, 3.67:1 on the panel, 3.19:1 over night shading). The edge does most of the work: a much brighter fill would hide the lines drawn over it. One grouped rule draws it, with `--band-edge-width` set to 0 in light and 1px in dark. Light still needs a valid 3:1 token value for the contrast test.
- Forecast bands get a brighter fill, `--c-band-forecast` (dark `#33476a`, 1.76:1, up from 1.25:1; light is today's `#dde6f0`), applied by overriding `--c-band-outer` inside the forecast charts. The year-to-date chart keeps its fills because its two bands must differ from each other.
- `--c-band-tmax` becomes `#5a4730` (1.86:1) and `--c-band-tmin` `#2f4a66` (1.80:1).
- `--c-freeze` becomes `#94a0b8`, since the 32 F line would drop to 2.62:1 on the new band (3.55:1 after).
- `.bar-range` (daily rain range) uses `--c-range-precip`, the same colour as the hourly range, in both themes. Its median dot gets a `--surface` outline so it stays visible on the bar.
- `contrast.test.ts` adds the new band to `BANDS` and as a backdrop for forecast, feels, dew, freeze, accumulated and snow outline.

**B. Clickable legends.** A click, Enter or Space on a legend item hides or shows that series and its tooltip row. A hidden item is dimmed and struck through. Axes do not rescale. State lasts while that chart is on screen.
- The hidden set is a `SvelteSet` keyed by panel name plus the CSS class that legend items, layers and tooltip rows already share. A `visibleRows` function in the existing `tooltip.ts` filters tooltip rows. No new file.
- Three marks need explicit handling: wind arrows (glyphs, plus a class on the "Wind from" row), the year-to-date outer and inner bands (hide together), and the daily median circles (follow "Median").
- Buttons get accessible names such as "Hourly rain series", so they do not clash with the Rain tab, and `aria-pressed`. A legend becomes buttons, and loses `aria-hidden`, only when the chart passes a toggle handler, so the forecast-changes legend is untouched.
- Only the stack has its legend inside the slider. There, `role="slider"`, focus and the aria values move to a `<g>` around the plot; pointer handling stays on the `<svg>`. The other charts already have separate legends.
- Applies to the stack, the daily chart and the year-to-date chart.

**C. Forecast-change layout.** "How the forecast changed" on the station page always uses 3 columns, so 7 days make rows of 3, 3 and 1. Today the column count depends on width, and a wide window puts all 7 in one row. This replaces the width-based count in `facetLayout`.

**D. Precipitation panel fixes.** Rain bars show rain only: `max(0, precip_in - snow_in / 7)`. Snow keeps its hatched bars and axis. "Hourly rain" keeps its name, which is now accurate. "Rain range" becomes "Precipitation range", because the ensemble value is total liquid. The ratio of 7 is exact for GFS, ECMWF and GEM; for NBM it was off by 0.01 in or more in 3 of 122 snow hours.

The accumulated band is drawn first in this panel. Today it is painted over the rain bars and range marks: with live Helena data it covered the tops of all 12 rain bars and 56 of 66 range marks.

**Tests and docs**
- Unit: `visibleRows`, rain split, 3-column layout, contrast.
- Playwright: legend by mouse and keyboard. Update tests that expect an `aria-hidden` legend, no "Precipitation" button, slider values on `panel-stack`, or the old column counts.
- Docs: guide 01 (legends, colours, layout) and the superseded layout rule in proposal 09.

## 2. Later, only if Rodney asks: model choice and wind range

Reviewed three times and kept here so it need not be redone. Needs API changes, no database changes. NBM is the chosen default (Rodney, 2026-12-28).

**F. Model parameter (4).** `GET /forecast?model=` and `/forecast/changes?model=` accept `nbm`, `gfs`, `ecmwf` (9 km `ecmwf_ifs`) or `gem`; anything else is 422; omitted means the default, `nbm`.
- One Rust enum maps to the Open-Meteo name, passed to the trait's `forecast` and `previous_runs`. Both API cache keys gain the model. The ensemble request and cache stay shared.
- The response's `model` reports the model used, replacing two hard-coded strings.
- Replay ignores the model, so there are no per-model recordings.
- The per-user forecast limit goes from 20/min, burst 10 to 60/min, burst 30. A five-station dashboard makes 5 requests per switch, so today a second quick switch would fail.
- ICON is left out: it does not fill the 7-day chart.

**G. Model dropdown (4).** One `ModelSelect` component (a native `<select>`) on the dashboard's Forecast view and the station page. The choice drives the forecast and the changes view, and is remembered in `localStorage`, reusing the theme code's safe storage access. The ensemble range stays ECMWF for every model, and the caption already says so.
- The browser cache keys (`forecast|...` and `forecast-changes|...` in `endpoints.ts`) gain the model. The parameter is left off for the default model.
- While a new model loads, the current forecast and changes charts stay on screen, dimmed, so hidden series, the chosen day and the chosen tab are kept. `createResource` already keeps the old data, so this is a change of template order in `ForecastRow` and `StationForecast`: error, then data (dimmed while loading), then the loading block. `StationForecast` also stops making the changes request wait for the forecast; it never uses the forecast's data, and the wait is what would blank the changes chart.
- All-null pressure: no line, axis, legend item or tooltip row.
- The "Chance of rain" tab, and its "not available before October 2024" note, are hidden when `changes.model` is ECMWF or GEM, which have no history for it. If that tab was selected, the view falls back to Rain.

**H. Wind range (5).** Add `wind_speed_10m` to the ensemble request, with `wind_speed_unit=mph` (today that request sends no wind unit and would return km/h). Return `ensemble.hourly.wind_mph` as p10/p50/p90 and draw the band behind the speed line, with p90 included in the panel's scale. Wind stays out of the strict 51-member check, so responses without wind give nulls and no band. Direction has no range: percentiles of a compass bearing are not meaningful.

Tests: enum parsing, 422 for unknown models, cache separation, upstream `models=` and `wind_speed_unit`, the reported model, null pressure, wind present and absent, stored model, a model switch keeping hidden series. Fixtures are not re-recorded. Docs: guides 00, 01 and 02, proposals 06 and 07.

## 3. Facts checked 2026-12-28 (live API calls, city coordinates)

- Every field the API asks for is present for `ncep_nbm_conus`, `gfs_seamless`, `ecmwf_ifs` and `gem_seamless`. Missing data arrives as nulls, which `parse_forecast` accepts.
- `pressure_msl` is all null for NBM.
- Hours available out of 384: GFS 384, ECMWF 354, NBM 270, GEM 246, ICON 162.
- Previous runs: temperature and precipitation exist for all four at every lead. Chance of precipitation at earlier leads exists only for GFS and NBM. NBM had no data in Jan 2024 and had data in Oct 2024.
- ECMWF ensemble has 51 members for `wind_speed_10m`. Adding three more variables grew the response from 0.21 MB to 0.50 MB (cap 4 MB).
- NBM covers the continental US only. It has no ensemble.
- Open-Meteo documents 7 cm of snow as 10 mm of water. NBM's own ratio varies by hour.
