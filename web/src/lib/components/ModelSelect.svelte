<script lang="ts">
  import { FORECAST_MODELS, forecastModel, setForecastModel, type ForecastModel } from '$lib/forecastModel.svelte';
</script>

<label class="small">
  Model
  <select value={forecastModel.value} onchange={(e) => setForecastModel(e.currentTarget.value as ForecastModel)}>
    {#each FORECAST_MODELS as m (m.id)}<option value={m.id}>{m.label}</option>{/each}
  </select>
</label>
