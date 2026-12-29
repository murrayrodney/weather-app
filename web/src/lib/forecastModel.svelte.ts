// The forecast model the person picked (proposal 10 G): one choice for every station, page and the forecast-change view.
// Kept in localStorage with the theme code's safe access; missing or unknown is NBM.
import { defaultStore } from '$lib/theme/theme';

export const FORECAST_MODELS = [
  { id: 'nbm', label: 'NBM' },
  { id: 'gfs', label: 'GFS' },
  { id: 'ecmwf', label: 'ECMWF' },
  { id: 'gem', label: 'GEM' }
] as const;

export type ForecastModel = (typeof FORECAST_MODELS)[number]['id'];

export const MODEL_KEY = 'forecast-model';

export function readModel(): ForecastModel {
  try {
    const saved = defaultStore()?.getItem(MODEL_KEY);
    return FORECAST_MODELS.find((m) => m.id === saved)?.id ?? 'nbm';
  } catch {
    return 'nbm';
  }
}

export const forecastModel = $state({ value: readModel() });

export function setForecastModel(model: ForecastModel): void {
  forecastModel.value = model;
  try {
    defaultStore()?.setItem(MODEL_KEY, model);
  } catch {
    // refused storage: the choice lasts for this visit
  }
}
