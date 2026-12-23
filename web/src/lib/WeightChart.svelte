<script lang="ts">
	import type { WeighIn } from '#lib/api.ts';
	import { dayNumber, formatDate, formatDay, formatKg, formatNumber } from '#lib/format.ts';

	let { weighIns, targetKg }: { weighIns: WeighIn[]; targetKg: number | null } = $props();

	const MARGIN = { top: 12, right: 8, bottom: 32, left: 32 };
	const RANGES = [
		{ label: 'Mese', days: 30 },
		{ label: '3 mesi', days: 91 },
		{ label: 'Anno', days: 365 },
		{ label: 'Tutto', days: Infinity }
	];

	let width = $state(0);
	const height = $derived(width < 640 ? 260 : 360);
	let rangeDays = $state(91);
	let selectedIndex = $state<number | null>(null);

	const points = $derived.by(() => {
		const all = weighIns.map((w) => ({ ...w, x: dayNumber(w.day) }));
		const last = all.at(-1)?.x ?? 0;
		return all.filter((p) => last - p.x <= rangeDays);
	});
	const selected = $derived(selectedIndex === null ? undefined : points[selectedIndex]);
	const shown = $derived(selected ?? points.at(-1));

	const xDomain = $derived.by(() => {
		const first = points[0]?.x ?? 0;
		const last = points.at(-1)?.x ?? 0;
		// A single day still needs some width to sit in the middle of.
		return first === last ? [first - 1, last + 1] : [first, last];
	});
	const yTicks = $derived.by(() => {
		const values = points.flatMap((p) => [p.kg, p.trend_kg]);
		// The longest range shows the whole way to the goal. In the others it would flatten the trend.
		if (rangeDays === Infinity && targetKg !== null) values.push(targetKg);
		const low = Math.min(...values);
		const high = Math.max(...values);
		const step = [0.5, 1, 2, 5, 10, 20, 50].find((s) => (high - low) / s <= 3) ?? 100;
		const from = Math.floor(low / step);
		const to = Math.max(Math.ceil(high / step), from + 2);
		return Array.from({ length: to - from + 1 }, (_, i) => (from + i) * step);
	});
	const xTicks = $derived.by(() => {
		const [first = 0, last = 0] = xDomain;
		const count = Math.min(width < 480 ? 3 : 5, last - first + 1);
		const ticks = Array.from({ length: count }, (_, i) =>
			Math.round(first + ((last - first) * i) / (count - 1))
		);
		return [...new Set(ticks)];
	});

	const x = (day: number) => {
		const [first = 0, last = 1] = xDomain;
		const plotWidth = width - MARGIN.left - MARGIN.right;
		return MARGIN.left + ((day - first) / (last - first)) * plotWidth;
	};
	const y = (kg: number) => {
		const bottom = yTicks[0] ?? 0;
		const top = yTicks.at(-1) ?? 1;
		const plotHeight = height - MARGIN.top - MARGIN.bottom;
		return MARGIN.top + ((top - kg) / (top - bottom)) * plotHeight;
	};

	const line = $derived(points.map((p) => `${x(p.x)},${y(p.trend_kg)}`).join(' '));
	const targetVisible = $derived(
		targetKg !== null && targetKg >= (yTicks[0] ?? 0) && targetKg <= (yTicks.at(-1) ?? 0)
	);
	const tickFormat = $derived<Intl.DateTimeFormatOptions>(
		(xDomain[1] ?? 0) - (xDomain[0] ?? 0) > 300
			? { month: 'short', year: '2-digit' }
			: { day: 'numeric', month: 'short' }
	);

	function selectNearest(event: PointerEvent & { currentTarget: SVGSVGElement }) {
		const pointer = event.clientX - event.currentTarget.getBoundingClientRect().left;
		let nearest = 0;
		points.forEach((p, i) => {
			const best = points[nearest];
			if (best && Math.abs(x(p.x) - pointer) < Math.abs(x(best.x) - pointer)) nearest = i;
		});
		selectedIndex = nearest;
	}

	function moveSelection(event: KeyboardEvent) {
		const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
		if (step === undefined) return;
		event.preventDefault();
		const from = selectedIndex ?? points.length - 1;
		selectedIndex = Math.min(points.length - 1, Math.max(0, from + step));
	}
</script>

<div class="ranges" role="group" aria-label="Periodo">
	{#each RANGES as range (range.label)}
		<button
			aria-pressed={rangeDays === range.days}
			onclick={() => {
				rangeDays = range.days;
				selectedIndex = null;
			}}
		>
			{range.label}
		</button>
	{/each}
</div>

<!-- The readout has a fixed place, so that a finger on the chart never covers it. -->
<p class="readout" aria-live="polite">
	{#if shown}
		<span><i class="trend"></i>Tendenza <strong>{formatKg(shown.trend_kg)}</strong></span>
		<span><i class="scale"></i>Bilancia <strong>{formatKg(shown.kg)}</strong></span>
		<span class="day">{formatDate(shown.x)}</span>
	{/if}
</p>

<div bind:clientWidth={width}>
	{#if width > 0}
		<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
		<svg
			{width}
			{height}
			role="img"
			aria-label="Peso nel tempo. Usa le frecce sinistra e destra per leggere ogni giorno."
			tabindex="0"
			onpointerdown={selectNearest}
			onpointermove={selectNearest}
			onpointerleave={() => (selectedIndex = null)}
			onkeydown={moveSelection}
			onblur={() => (selectedIndex = null)}
		>
			{#each yTicks as tick (tick)}
				<line class="grid" x1={MARGIN.left} x2={width - MARGIN.right} y1={y(tick)} y2={y(tick)} />
				<text x="0" y={y(tick)} dy="0.35em">{formatNumber(tick)}</text>
			{/each}
			{#each xTicks as tick, i (tick)}
				<text
					x={x(tick)}
					y={height - 6}
					text-anchor={i === 0 ? 'start' : i === xTicks.length - 1 ? 'end' : 'middle'}
				>
					{formatDay(tick, tickFormat)}
				</text>
			{/each}

			{#if targetVisible && targetKg !== null}
				<line
					class="goal"
					x1={MARGIN.left}
					x2={width - MARGIN.right}
					y1={y(targetKg)}
					y2={y(targetKg)}
				/>
			{/if}
			{#if points.length <= 100}
				{#each points as point (point.day)}
					<circle class="scale" cx={x(point.x)} cy={y(point.kg)} r="3" />
				{/each}
			{/if}
			<polyline points={line} />
			{#if targetVisible && targetKg !== null}
				<text class="goal" x={MARGIN.left} y={y(targetKg) - 8}>
					Obiettivo {formatKg(targetKg)} kg
				</text>
			{/if}

			{#if selected}
				<line
					class="crosshair"
					x1={x(selected.x)}
					x2={x(selected.x)}
					y1={MARGIN.top}
					y2={height - MARGIN.bottom}
				/>
				<circle class="scale selected" cx={x(selected.x)} cy={y(selected.kg)} r="4" />
			{/if}
			{#if shown}
				<circle class="trend-dot" cx={x(shown.x)} cy={y(shown.trend_kg)} r="6" />
			{/if}
		</svg>
	{/if}
</div>

<style>
	.ranges {
		display: flex;
		gap: 0.25rem;
		max-width: 26rem;
	}

	.ranges button {
		flex: 1;
		padding: 0;
		color: var(--text-muted);
		font-size: 0.875rem;
		font-weight: 400;
	}

	.ranges button[aria-pressed='true'] {
		background: var(--subtle);
		box-shadow: inset 0 0 0 1.5px var(--secondary);
		color: var(--text);
		font-weight: 500;
	}

	.readout {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0 0.75rem;
		min-height: 1.5rem;
		margin-block: 1rem 0.5rem;
		color: var(--text-muted);
		font-size: 0.875rem;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.readout strong {
		color: var(--text);
		font-weight: 500;
	}

	.readout .day {
		margin-left: auto;
	}

	i {
		display: inline-block;
		margin-right: 0.375rem;
		vertical-align: middle;
	}

	i.trend {
		width: 0.875rem;
		height: 3px;
		border-radius: 2px;
		background: var(--orange);
	}

	i.scale {
		width: 0.375rem;
		height: 0.375rem;
		border-radius: 50%;
		background: var(--control);
	}

	svg {
		display: block;
		/* Sideways movement reads the chart, and vertical movement still scrolls the page. */
		touch-action: pan-y;
	}

	text {
		fill: var(--text-muted);
		font-size: 0.75rem;
		font-variant-numeric: tabular-nums;
	}

	/* Keeps the label readable where dots or the trend pass behind it. */
	text.goal {
		stroke: var(--background);
		stroke-width: 4;
		paint-order: stroke;
	}

	.grid {
		stroke: var(--border);
	}

	.crosshair {
		stroke: var(--control);
	}

	line.goal {
		stroke: var(--text-muted);
		stroke-dasharray: 4 5;
	}

	circle.scale {
		fill: var(--control);
	}

	circle.scale.selected {
		fill: var(--text-muted);
		stroke: var(--background);
		stroke-width: 2;
	}

	polyline {
		fill: none;
		stroke: var(--orange);
		stroke-width: 3;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.trend-dot {
		fill: var(--orange);
		stroke: var(--background);
		stroke-width: 2.5;
	}
</style>
