<script lang="ts">
	import type { Night } from '#lib/api.ts';
	import {
		dayNumber,
		formatDate,
		formatDay,
		formatDuration,
		formatNumber,
		today
	} from '#lib/format.ts';

	let { nights, minMinutes }: { nights: Night[]; minMinutes: number } = $props();

	const MARGIN = { left: 32, right: 8 };
	/** The hours, then the satisfaction, then the dates. Both parts share the same days. */
	const HOURS = { top: 12, bottom: 192 };
	const QUALITY = { top: 244, bottom: 324 };
	const HEIGHT = 356;
	/** Longer periods show the average of each week, because single nights would be too thin. */
	const RANGES = [
		{ label: '2 settimane', days: 14, step: 1 },
		{ label: 'Mese', days: 30, step: 1 },
		{ label: '3 mesi', days: 91, step: 7 },
		{ label: 'Anno', days: 364, step: 7 }
	] as const;

	let width = $state(0);
	let range = $state.raw<(typeof RANGES)[number]>(RANGES[0]);
	let selectedIndex = $state<number | null>(null);

	const lastDay = $derived(Math.max(dayNumber(today()), dayNumber(nights.at(-1)?.day ?? today())));
	const slots = $derived(range.days / range.step);
	const firstDay = $derived(lastDay - range.days + 1);

	/** One for each night or week that has data. */
	const points = $derived.by(() => {
		const groups = new Map<number, Night[]>();
		for (const night of nights) {
			const slot = Math.floor((dayNumber(night.day) - firstDay) / range.step);
			if (slot < 0) continue;
			const group = groups.get(slot);
			if (group) group.push(night);
			else groups.set(slot, [night]);
		}
		return [...groups].map(([slot, group]) => ({
			slot,
			day: firstDay + slot * range.step,
			minutes: group.reduce((sum, n) => sum + n.minutes, 0) / group.length,
			quality: group.reduce((sum, n) => sum + n.quality, 0) / group.length
		}));
	});
	const selected = $derived(selectedIndex === null ? undefined : points[selectedIndex]);
	const shown = $derived(selected ?? points.at(-1));

	const topHour = $derived(
		Math.max(8, Math.ceil(Math.max(minMinutes, ...points.map((p) => p.minutes)) / 120) * 2)
	);
	const hourTicks = $derived(
		Array.from({ length: Math.floor(topHour / (topHour > 12 ? 4 : 2)) + 1 }, (_, i) =>
			topHour > 12 ? i * 4 : i * 2
		)
	);
	const dayTicks = $derived.by(() => {
		const count = width < 480 ? 3 : 5;
		return Array.from({ length: count }, (_, i) =>
			Math.round(firstDay + ((range.days - 1) * i) / (count - 1))
		);
	});
	const tickFormat = $derived<Intl.DateTimeFormatOptions>(
		range.days > 300 ? { month: 'short', year: '2-digit' } : { day: 'numeric', month: 'short' }
	);

	const slotWidth = $derived((width - MARGIN.left - MARGIN.right) / slots);
	const barWidth = $derived(Math.min(24, slotWidth - 2));
	const center = (slot: number) => MARGIN.left + (slot + 0.5) * slotWidth;
	const yHours = (minutes: number) =>
		HOURS.bottom - (minutes / 60 / topHour) * (HOURS.bottom - HOURS.top);
	const yQuality = (quality: number) =>
		QUALITY.bottom - ((quality - 1) / 4) * (QUALITY.bottom - QUALITY.top);

	/** A bar with a rounded top that stands on the line at the bottom. */
	function bar(slot: number, minutes: number) {
		const left = center(slot) - barWidth / 2;
		const top = yHours(minutes);
		const radius = Math.min(4, barWidth / 2, HOURS.bottom - top);
		return `M${left} ${HOURS.bottom}V${top + radius}q0 ${-radius} ${radius} ${-radius}h${barWidth - 2 * radius}q${radius} 0 ${radius} ${radius}V${HOURS.bottom}Z`;
	}

	const line = $derived(points.map((p) => `${center(p.slot)},${yQuality(p.quality)}`).join(' '));

	function selectNearest(event: PointerEvent & { currentTarget: SVGSVGElement }) {
		const pointer = event.clientX - event.currentTarget.getBoundingClientRect().left;
		let nearest = 0;
		points.forEach((p, i) => {
			const best = points[nearest];
			if (best && Math.abs(center(p.slot) - pointer) < Math.abs(center(best.slot) - pointer)) {
				nearest = i;
			}
		});
		selectedIndex = nearest;
	}

	function moveSelection(event: KeyboardEvent) {
		const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
		if (step === undefined) return;
		event.preventDefault();
		const from = selectedIndex ?? points.length - 1;
		selectedIndex = Math.max(0, Math.min(points.length - 1, from + step));
	}
</script>

<div class="ranges" role="group" aria-label="Periodo">
	{#each RANGES as option (option.label)}
		<button
			aria-pressed={range === option}
			onclick={() => {
				range = option;
				selectedIndex = null;
			}}
		>
			{option.label}
		</button>
	{/each}
</div>

<!-- The readout has a fixed place, so that a finger on the chart never covers it. -->
<p class="readout" aria-live="polite">
	{#if shown}
		<span>Sonno <strong>{formatDuration(shown.minutes)}</strong></span>
		<span>Soddisfazione <strong>{formatNumber(shown.quality)} su 5</strong></span>
		<span class="day">
			{range.step === 1 ? formatDate(shown.day) : `Media dei 7 giorni da: ${formatDate(shown.day)}`}
		</span>
	{:else}
		Nessuna notte segnata in questo periodo.
	{/if}
</p>

<div bind:clientWidth={width}>
	{#if width > 0}
		<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
		<svg
			{width}
			height={HEIGHT}
			role="img"
			aria-label="Ore di sonno e soddisfazione nel tempo. Usa le frecce sinistra e destra per leggere ogni valore."
			tabindex="0"
			onpointerdown={selectNearest}
			onpointermove={selectNearest}
			onpointerleave={() => (selectedIndex = null)}
			onkeydown={moveSelection}
			onblur={() => (selectedIndex = null)}
		>
			{#each hourTicks as tick (tick)}
				{const y = $derived(yHours(tick * 60))}
				<line class="grid" x1={MARGIN.left} x2={width - MARGIN.right} y1={y} y2={y} />
				<text x="0" {y} dy="0.35em">{tick} h</text>
			{/each}
			{#each points as point (point.slot)}
				<path
					class={{ enough: point.minutes >= minMinutes, faded: selected && selected !== point }}
					d={bar(point.slot, point.minutes)}
				/>
			{/each}
			<line
				class="minimum"
				x1={MARGIN.left}
				x2={width - MARGIN.right}
				y1={yHours(minMinutes)}
				y2={yHours(minMinutes)}
			/>

			<text class="title" x="0" y={QUALITY.top - 20}>Soddisfazione</text>
			{#each [1, 3, 5] as tick (tick)}
				{const y = $derived(yQuality(tick))}
				<line class="grid" x1={MARGIN.left} x2={width - MARGIN.right} y1={y} y2={y} />
				<text x="0" {y} dy="0.35em">{tick}</text>
			{/each}
			<polyline points={line} />
			{#each points as point (point.slot)}
				<circle
					cx={center(point.slot)}
					cy={yQuality(point.quality)}
					r={point === selected ? 6 : points.length > 31 ? 2.5 : 4}
				/>
			{/each}

			{#each dayTicks as tick, i (tick)}
				<text
					x={center(Math.floor((tick - firstDay) / range.step))}
					y={HEIGHT - 6}
					text-anchor={i === 0 ? 'start' : i === dayTicks.length - 1 ? 'end' : 'middle'}
				>
					{formatDay(tick, tickFormat)}
				</text>
			{/each}
		</svg>
	{/if}
</div>
<ul>
	<li><i class="enough"></i>Almeno {formatDuration(minMinutes)}</li>
	<li><i></i>Sotto il minimo</li>
	<li><i class="line"></i>Minimo</li>
</ul>

<style>
	.ranges {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem;
		max-width: 28rem;
	}

	.ranges button {
		flex: 1 0 auto;
		padding-inline: 0.5rem;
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

	/* Two lines on a phone, whatever is selected, so that the chart does not move. */
	.readout {
		display: flex;
		flex-wrap: wrap;
		align-content: start;
		gap: 0 0.75rem;
		min-height: 2.625rem;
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

	text.title {
		fill: var(--text);
		font-size: 0.875rem;
		font-weight: 500;
	}

	.grid {
		stroke: var(--border);
	}

	path {
		fill: var(--control);
	}

	path.enough {
		fill: var(--orange);
	}

	path.faded {
		opacity: 0.45;
	}

	.minimum {
		stroke: var(--text);
		stroke-width: 1.5;
		stroke-dasharray: 4 5;
	}

	polyline {
		fill: none;
		stroke: var(--control);
		stroke-width: 2;
		stroke-linejoin: round;
	}

	circle {
		fill: var(--text);
		stroke: var(--background);
		stroke-width: 2;
	}

	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 1.25rem;
		margin: 1rem 0 0;
		padding: 0;
		color: var(--text-muted);
		font-size: 0.875rem;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		gap: 0.375rem;
	}

	i {
		width: 0.75rem;
		height: 0.75rem;
		border-radius: 2px;
		background: var(--control);
	}

	i.enough {
		background: var(--orange);
	}

	i.line {
		width: 1rem;
		height: 0;
		border-top: 1.5px dashed var(--text);
		border-radius: 0;
		background: none;
	}

	@media (min-width: 40rem) {
		.readout {
			min-height: 1.5rem;
		}

		.readout .day {
			margin-left: auto;
		}
	}
</style>
