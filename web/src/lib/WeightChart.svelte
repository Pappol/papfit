<script lang="ts">
	import type { WeighIn } from '#lib/api.ts';
	import { dayNumber, formatDate, formatDay, formatKg } from '#lib/format.ts';

	let { weighIns, targetKg }: { weighIns: WeighIn[]; targetKg: number | null } = $props();

	const HEIGHT = 240;
	const MARGIN = { top: 12, right: 12, bottom: 28, left: 36 };
	const RANGES = [
		{ label: '1 month', days: 30 },
		{ label: '3 months', days: 91 },
		{ label: '1 year', days: 365 },
		{ label: 'All', days: Infinity }
	];

	let width = $state(0);
	let rangeDays = $state(91);
	let selectedIndex = $state<number | null>(null);

	const points = $derived.by(() => {
		const all = weighIns.map((w) => ({ ...w, x: dayNumber(w.day) }));
		const last = all.at(-1)?.x ?? 0;
		return all.filter((p) => last - p.x <= rangeDays);
	});
	const selected = $derived(selectedIndex === null ? undefined : points[selectedIndex]);
	const marked = $derived(selected ?? points.at(-1));

	const xDomain = $derived.by(() => {
		const first = points[0]?.x ?? 0;
		const last = points.at(-1)?.x ?? 0;
		// A single day still needs some width to sit in the middle of.
		return first === last ? [first - 1, last + 1] : [first, last];
	});
	const yTicks = $derived.by(() => {
		const values = points.flatMap((p) => [p.kg, p.trend_kg]);
		const low = Math.min(...values);
		const high = Math.max(...values);
		const step = [0.5, 1, 2, 5, 10, 20, 50].find((s) => (high - low) / s <= 4) ?? 100;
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
		const plotHeight = HEIGHT - MARGIN.top - MARGIN.bottom;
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

<div class="ranges" role="group" aria-label="Time range">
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
	{#if selected}
		<strong>{formatKg(selected.trend_kg)} kg</strong> trend,
		<strong>{formatKg(selected.kg)} kg</strong> on the scale, {formatDate(selected.x)}
	{:else}
		<span class="key trend"></span> Trend
		<span class="key scale"></span> Scale
		{#if targetVisible}<span class="key goal"></span> Goal{/if}
	{/if}
</p>

<div bind:clientWidth={width}>
	{#if width > 0}
		<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
		<svg
			{width}
			height={HEIGHT}
			role="img"
			aria-label="Weight over time. Use the left and right arrow keys to read each day."
			tabindex="0"
			onpointerdown={selectNearest}
			onpointermove={selectNearest}
			onpointerleave={() => (selectedIndex = null)}
			onkeydown={moveSelection}
			onblur={() => (selectedIndex = null)}
		>
			{#each yTicks as tick (tick)}
				<line class="grid" x1={MARGIN.left} x2={width - MARGIN.right} y1={y(tick)} y2={y(tick)} />
				<text x={MARGIN.left - 8} y={y(tick)} dy="0.35em" text-anchor="end">{tick}</text>
			{/each}
			{#each xTicks as tick, i (tick)}
				<text
					x={x(tick)}
					y={HEIGHT - 6}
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
					<circle class="scale" cx={x(point.x)} cy={y(point.kg)} r="2.5" />
				{/each}
			{/if}
			<polyline class="trend" points={line} />

			{#if selected}
				<line
					class="crosshair"
					x1={x(selected.x)}
					x2={x(selected.x)}
					y1={MARGIN.top}
					y2={HEIGHT - MARGIN.bottom}
				/>
				<circle class="scale selected" cx={x(selected.x)} cy={y(selected.kg)} r="4" />
			{/if}
			{#if marked}
				<circle class="trend-dot" cx={x(marked.x)} cy={y(marked.trend_kg)} r="5" />
			{/if}
		</svg>
	{/if}
</div>

<style>
	.ranges {
		display: flex;
		gap: 0.25rem;
	}

	.ranges button {
		flex: 1;
		min-height: 2.75rem;
		padding: 0;
		border: 0;
		border-radius: 0.5rem;
		background: none;
		color: var(--text-muted);
		font: inherit;
		font-size: 0.875rem;
	}

	.ranges button[aria-pressed='true'] {
		background: var(--background);
		color: var(--text);
		font-weight: 600;
	}

	.readout {
		min-height: 1.5rem;
		margin-block: 0.5rem;
		color: var(--text-muted);
		font-size: 0.875rem;
	}

	.readout strong {
		color: var(--text);
	}

	.key {
		display: inline-block;
		width: 1rem;
		margin-right: 0.25rem;
		border-top: 2px solid var(--accent);
		vertical-align: middle;
	}

	.key:not(:first-child) {
		margin-left: 1rem;
	}

	.key.scale {
		width: 0.375rem;
		height: 0.375rem;
		border: 0;
		border-radius: 50%;
		background: var(--text-muted);
	}

	.key.goal {
		border-top: 1.5px dashed var(--text-muted);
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

	.grid {
		stroke: var(--border);
	}

	.crosshair {
		stroke: var(--text-muted);
	}

	line.goal {
		stroke: var(--text-muted);
		stroke-width: 1.5;
		stroke-dasharray: 6 4;
	}

	circle.scale {
		fill: var(--text-muted);
		opacity: 0.6;
	}

	circle.scale.selected {
		opacity: 1;
		stroke: var(--surface);
		stroke-width: 2;
	}

	polyline {
		fill: none;
		stroke: var(--accent);
		stroke-width: 2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.trend-dot {
		fill: var(--accent);
		stroke: var(--surface);
		stroke-width: 2;
	}
</style>
