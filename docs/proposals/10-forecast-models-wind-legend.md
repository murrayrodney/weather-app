# Proposal 10: range colours, clickable legends, forecast-change layout

Status: section 1 is built. Section 2 was approved on 2026-12-28 and is being built. Scope cut on 2026-12-28: Rodney found the precipitation, wind and forecast-change charts on the station page, so the dashboard stays as it is.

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

## 2. Model choice and wind range

Approved by Rodney on 2026-12-28. No database changes. Two PRs, both from `main`; the API must be live before the web PR merges, because Netlify previews and the live site use the production API, and the old API answers 422 to an unknown query key.

**F. API: model parameter.** `GET /forecast?model=` and `/forecast/changes?model=` accept `nbm`, `gfs`, `ecmwf` or `gem`; anything else is 422 `validation_failed`.
- Omitted means `gfs`, so the site that is already live does not change when the API ships. The web app always sends the model.
- One Rust enum maps the short id to the Open-Meteo name (`ncep_nbm_conus`, `gfs_seamless`, `ecmwf_ifs`, `gem_seamless`), passed to the trait's `forecast` and `previous_runs`. The forecast and changes cache keys gain the model. The ensemble request and its cache stay shared.
- The response's `model` stays the Open-Meteo name, now of the model used.
- Replay ignores the model, so there are no per-model recordings.
- The per-user forecast limit goes from 20/min, burst 10 to 30/min, burst 20. 60/min would let one user spend the whole upstream allowance (60/min).

**G. Web: model dropdown.** One `ModelSelect` (a native `<select>`: NBM, GFS, ECMWF, GEM) after the dashboard's view tabs, in the Forecast view only, and in a controls row under the station page's Forecast heading, outside the loading and error branches. One shared store drives both pages and the changes view. It is remembered in `localStorage` with the theme code's safe storage access; missing or unknown means `nbm`.
- The model is always sent, and is part of both browser cache keys.
- While a new model loads, the current charts stay, dimmed by a class with `aria-busy`: the template order becomes error, data, loading. The changes request no longer waits for the forecast. Hidden series, day, tab and metric survive a switch.
- All-null pressure (NBM): no line, right axis, legend item, tooltip row or mention in the aria label.
- "Chance of rain" and its "not available before October 2024" note are hidden when `changes.model` is ECMWF or GEM; a selected Chance tab falls back to Rain and comes back with a model that has it.

**H. Wind range.** The API adds `wind_speed_10m` to the ensemble request with `wind_speed_unit=mph` and returns `ensemble.hourly.wind_mph` as p10/p50/p90. Wind is outside the strict 51-member error check: anything but 51 members gives nulls, never percentiles of a partial set. The web app draws the band behind the speed line, with p90 in the panel's domain, plus a legend item and tooltip row. No wind median line, and no range for gusts or direction. No new colour token.

**Range labels.** The range and median always come from the ECMWF ensemble, and often do not surround another model's line (section 3). They stay for every model, labelled "ECMWF range" and "ECMWF median" in the hourly and daily legends and tooltips, so they read as a second opinion.

## 3. Facts checked 2026-12-28 (live API calls, city coordinates)

- Every field the API asks for is present for `ncep_nbm_conus`, `gfs_seamless`, `ecmwf_ifs` and `gem_seamless`. Missing data arrives as nulls, which `parse_forecast` accepts.
- `pressure_msl` is all null for NBM.
- Hours available out of 384 (varies a little by run): GFS 384, ECMWF 354-366, NBM 270-276, GEM 246, ICON 162. A partly covered last day has null daily values.
- Previous runs: temperature and precipitation exist for all four at every lead for current dates. History at leads 1-7 starts in Jan 2024 or earlier for GFS and GEM, Oct 2024 for NBM and Oct 2025 for ECMWF. Chance of precipitation at earlier leads exists only for GFS and NBM. NBM had no data in Jan 2024 and had data in Oct 2024.
- ECMWF ensemble has 51 members for `wind_speed_10m`. Adding three more variables grew the response from 0.21 MB to 0.50 MB (cap 4 MB).
- NBM covers the continental US only. It has no ensemble.
- Open-Meteo documents 7 cm of snow as 10 mm of water. NBM's own ratio varies by hour.
- Share of the next 168 hours in which each model's line lay inside the ECMWF ensemble p10-p90 (one snapshot, not a climatology). Temperature, Helena / Denver: NBM 53% / 5%, GFS 46% / 23%, ECMWF 27% / 93%, GEM 26% / 21%. Wind: NBM 54% / 42%, GFS 52% / 55%, ECMWF 38% / 76%, GEM 48% / 48%.
