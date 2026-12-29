import { beforeEach, describe, expect, it, vi } from 'vitest';
import { forecast, forecastChanges, STATION_ID } from '../../test/fixtures';
import { clearAllCaches } from './cache';
import { apiFetch } from './client';
import { getForecast, getForecastChanges } from './endpoints';

vi.mock('./client', () => ({ apiFetch: vi.fn() }));

const fetched = vi.mocked(apiFetch);
const paths = () => fetched.mock.calls.map((c) => c[0]);
const base = `/api/v1/stations/${STATION_ID}/forecast`;

beforeEach(() => {
  clearAllCaches();
  fetched.mockReset();
  fetched.mockImplementation(async (path: string) => (path.includes('/changes') ? forecastChanges() : forecast()));
});

describe('forecast requests carry the model', () => {
  it('sends ?model= and caches each model apart', async () => {
    await getForecast(STATION_ID, 'nbm');
    await getForecast(STATION_ID, 'nbm');
    await getForecast(STATION_ID, 'gfs');
    await getForecast(STATION_ID, 'nbm');
    expect(paths()).toEqual([`${base}?model=nbm`, `${base}?model=gfs`]);
  });

  it('does the same for the changes view', async () => {
    await getForecastChanges(STATION_ID, 'ecmwf', '2026-07-10', '2026-07-16');
    await getForecastChanges(STATION_ID, 'ecmwf', '2026-07-10', '2026-07-16');
    await getForecastChanges(STATION_ID, 'gem', '2026-07-10', '2026-07-16');
    expect(paths()).toEqual([
      `${base}/changes?model=ecmwf&from=2026-07-10&to=2026-07-16`,
      `${base}/changes?model=gem&from=2026-07-10&to=2026-07-16`
    ]);
  });
});
