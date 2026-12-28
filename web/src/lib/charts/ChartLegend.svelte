<script lang="ts">
  import { legendLayout, itemWidth, toggleSeries, LEGEND_ROW, LEGEND_SWATCH as SWATCH, type LegendItem } from './legend';
  import { WIND_ARROW } from './stackLayout';

  // Legend drawn inside a chart's SVG (proposal 08 section 1.1). Each swatch carries the series' own CSS class, so a
  // dash or colour change in app.css changes the mark and its legend together. With `hidden` each item is a button
  // that hides or shows its series; without it the legend is aria-hidden. Callers pass only the items they draw.
  let {
    items,
    x,
    y,
    width,
    name,
    hatchId,
    hidden,
    scope = ''
  }: {
    items: LegendItem[];
    x: number;
    y: number;
    width: number;
    name: string; // what the legend belongs to: its test id and, when clickable, its group's label
    hatchId?: string; // pattern id for the hatch swatch (the chart's own <pattern>)
    hidden?: Set<string>; // the chart's hidden series keys (scope + class)
    scope?: string;
  } = $props();

  const layout = $derived(legendLayout(items, width));

  function toggle(key: string) {
    if (hidden) toggleSeries(hidden, key);
  }

  // Enter and Space press the button; Space must not scroll the page.
  function onkey(e: KeyboardEvent, key: string) {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    e.preventDefault();
    toggle(key);
  }
</script>

<g
  class="chart-legend"
  role={hidden ? 'group' : undefined}
  aria-label={hidden ? `${name} legend` : undefined}
  aria-hidden={hidden ? undefined : 'true'}
  data-testid={`legend-${name}`}
>
  {#each layout.placed as p, i (i)}
    {@const sx = x + p.x}
    {@const cy = y + p.row * LEGEND_ROW + LEGEND_ROW / 2 - 1}
    {@const key = scope + p.item.cls}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (the tabindex comes with role="button") -->
    <g
      class="legend-item"
      role={hidden ? 'button' : undefined}
      tabindex={hidden ? 0 : undefined}
      aria-label={hidden ? `${p.item.label} series` : undefined}
      aria-pressed={hidden ? !hidden.has(key) : undefined}
      onclick={() => toggle(key)}
      onkeydown={(e) => onkey(e, key)}
    >
      {#if hidden}
        <rect class="legend-hit" x={sx - 3} y={cy - LEGEND_ROW / 2 + 2} width={itemWidth(p.item) + 6} height={LEGEND_ROW - 2} />
      {/if}
      {#if p.item.mark === 'line'}
        <line class={p.item.cls} x1={sx} x2={sx + SWATCH} y1={cy} y2={cy} />
      {:else if p.item.mark === 'band' || p.item.mark === 'area'}
        <rect class={p.item.cls} x={sx} y={cy - 5} width={SWATCH} height="10" />
      {:else if p.item.mark === 'bar'}
        <rect class={p.item.cls} x={sx + 6} y={cy - 6} width="10" height="12" />
      {:else if p.item.mark === 'hatch'}
        <rect class={p.item.cls} x={sx + 6} y={cy - 6} width="10" height="12" fill={hatchId ? `url(#${hatchId})` : undefined} />
      {:else if p.item.mark === 'arrow'}
        <path class={p.item.cls} transform={`translate(${sx + SWATCH / 2} ${cy}) rotate(90)`} d={WIND_ARROW} />
      {/if}
      <text class="legend-label" x={sx + SWATCH + 6} y={cy + 4}>{p.item.label}</text>
    </g>
  {/each}
</g>
