import { afterEach, describe, expect, it, vi } from 'vitest';
import { forecastModel, MODEL_KEY, readModel, setForecastModel } from './forecastModel.svelte';

afterEach(() => {
  vi.unstubAllGlobals();
  setForecastModel('nbm');
  localStorage.clear();
});

describe('forecast model store', () => {
  it('is NBM with nothing saved', () => {
    expect(readModel()).toBe('nbm');
  });

  it('reads back a saved choice and updates the shared value', () => {
    setForecastModel('ecmwf');
    expect(forecastModel.value).toBe('ecmwf');
    expect(localStorage.getItem(MODEL_KEY)).toBe('ecmwf');
    expect(readModel()).toBe('ecmwf');
  });

  it('reads an unknown saved value as NBM', () => {
    localStorage.setItem(MODEL_KEY, 'gfs_seamless');
    expect(readModel()).toBe('nbm');
  });

  it('works when storage is blocked: NBM, and a choice lasts for the visit', () => {
    const refuse = () => {
      throw new Error('blocked');
    };
    vi.stubGlobal('localStorage', { getItem: refuse, setItem: refuse, removeItem: refuse });
    expect(readModel()).toBe('nbm');
    setForecastModel('gem');
    expect(forecastModel.value).toBe('gem');
  });
});
