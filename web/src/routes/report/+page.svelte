<script lang="ts">
	import { getReport, type Report } from '#lib/api.ts';
	import {
		addDays,
		formatChange,
		formatDay,
		formatDuration,
		formatKcal,
		formatKg,
		formatNumber,
		today,
		weekdayIndex
	} from '#lib/format.ts';
	import Meter from '#lib/Meter.svelte';
	import PeriodHeader from '#lib/PeriodHeader.svelte';
	import Problem from '#lib/Problem.svelte';
	import { Task } from '#lib/task.svelte.ts';

	/** Opens on the last week that is complete, which on a Sunday is the one that ends today. */
	const lastSunday = addDays(today(), -((weekdayIndex(today()) + 1) % 7));
	let sunday = $state(lastSunday);
	/** Stays on screen, dimmed, while another week loads. */
	let loaded = $state.raw<{ sunday: string; report: Report }>();
	const task = new Task();

	const current = $derived(loaded?.sunday === sunday);
	const report = $derived(current || !task.error ? loaded?.report : undefined);
	const inProgress = $derived(sunday > today());
	const monday = $derived(addDays(sunday, -6));
	const dates = $derived.by(() => {
		const month = (day: string) => formatDay(day, { month: 'short' });
		const from = formatDay(monday, { day: 'numeric' });
		const to = formatDay(sunday, { day: 'numeric', month: 'short' });
		return month(monday) === month(sunday) ? `${from} – ${to}` : `${from} ${month(monday)} – ${to}`;
	});

	const isEmpty = $derived.by(() => {
		if (!report) return false;
		const { weight, diet, training, sleep } = report;
		const logged = diet.eaten_meals + diet.skipped_meals + diet.extras + training.minutes;
		return !weight && !sleep && logged === 0;
	});

	const mealDetails = ({ planned_meals, skipped_meals, extras, extras_kcal }: Report['diet']) =>
		[
			...(planned_meals ? [`Saltati: ${skipped_meals}`] : []),
			extras ? `Extra: ${extras}, ${formatKcal(extras_kcal)}` : 'Nessun extra'
		].join(' · ');

	const load = () =>
		task.run(async () => {
			const requested = sunday;
			const report = await getReport(requested > today() ? today() : requested);
			// A slow answer must not replace the week that was opened after it.
			if (requested === sunday) loaded = { sunday: requested, report };
		});

	function show(newSunday: string) {
		sunday = newSunday;
		task.clear();
		load();
	}

	load();
</script>

<svelte:head><title>Report settimanale, {dates} · Papfit</title></svelte:head>

<Problem {task} />

{#snippet section(name: string, value: string, details: string, share?: [number, number])}
	<section>
		<div class="row">
			<h2>{name}</h2>
			<strong>{value}</strong>
		</div>
		{#if share}<Meter value={share[0]} max={share[1]} />{/if}
		<p class="muted">{details}</p>
	</section>
{/snippet}

<div class="columns">
	<div>
		<PeriodHeader
			title={dates}
			subtitle={inProgress ? 'Report settimanale, in corso' : 'Report settimanale'}
			previousLabel="Settimana precedente"
			nextLabel="Settimana successiva"
			onprevious={() => show(addDays(sunday, -7))}
			onnext={inProgress || (sunday === today() && sunday === lastSunday)
				? undefined
				: () => show(addDays(sunday, 7))}
		/>
		{#if report}
			<div class={{ stale: !current }}>
				{#if isEmpty}
					<p class="prose">In questa settimana non c'è ancora niente di segnato.</p>
				{:else if report.weight?.change_kg != null}
					<p class="figure">
						{formatChange(report.weight.change_kg)} <small>kg di tendenza</small>
					</p>
					<p class="prose">
						Ora {formatKg(report.weight.trend_kg)} kg{report.weight.to_goal_kg === null
							? ''
							: `, ${formatKg(report.weight.to_goal_kg)} kg dall'obiettivo`}.
					</p>
				{:else if report.weight}
					<p class="figure">{formatKg(report.weight.trend_kg)} <small>kg di tendenza</small></p>
					<p class="prose">Dalla prossima settimana vedrai anche la variazione.</p>
				{:else}
					<p class="prose">In questa settimana non ci sono pesate.</p>
				{/if}
				{#each report.weight?.milestones ?? [] as milestone (milestone.kg)}
					<p class="milestone">
						{milestone.is_goal
							? 'Obiettivo raggiunto'
							: `Traguardo raggiunto: ${formatKg(milestone.kg)} kg`}
					</p>
				{/each}
			</div>
		{:else if !task.error}
			<p class="muted">Caricamento…</p>
		{/if}
	</div>

	{#if report && !isEmpty}
		{const { diet, training, sleep } = $derived(report)}
		<div class={{ stale: !current }}>
			{@render section(
				'Pasti',
				diet.planned_meals ? `${diet.eaten_meals} di ${diet.planned_meals}` : 'Nessun piano',
				mealDetails(diet),
				diet.planned_meals ? [diet.eaten_meals, diet.planned_meals] : undefined
			)}
			{#if diet.average_kcal !== null && diet.average_target_kcal !== null}
				{@render section(
					'Calorie al giorno',
					formatKcal(diet.average_kcal),
					`Obiettivo: ${formatKcal(diet.average_target_kcal)} · Giorni completi: ${diet.complete_days}`
				)}
			{:else if diet.planned_meals}
				{@render section(
					'Calorie al giorno',
					'–',
					'La media compare quando segni tutti i pasti di almeno un giorno.'
				)}
			{/if}
			{@render section(
				'Attività',
				training.planned ? `${training.done} di ${training.planned}` : `${training.minutes} min`,
				training.kcal
					? `${training.minutes} min in tutto, circa ${formatKcal(training.kcal)}`
					: `${training.minutes} min in tutto`,
				training.planned ? [training.done, training.planned] : undefined
			)}
			{#if sleep}
				{@render section(
					`Notti di almeno ${formatDuration(sleep.min_minutes)}`,
					`${sleep.enough_nights} di ${sleep.nights}`,
					`${formatDuration(sleep.average_minutes)} di media, soddisfazione ${formatNumber(sleep.average_quality)} su 5`,
					[sleep.enough_nights, sleep.nights]
				)}
			{/if}
		</div>
	{/if}
</div>

<style>
	.stale {
		opacity: 0.4;
		transition: opacity 150ms 200ms;
	}

	.figure + .prose {
		margin-top: 1.25rem;
	}

	.milestone {
		margin-top: 1.25rem;
		padding-left: 0.875rem;
		border-left: 3px solid var(--green);
		font-weight: 500;
	}

	section {
		padding-block: 1.25rem;
	}

	.row {
		margin-bottom: 0.5rem;
	}

	h2 {
		margin: 0;
	}

	strong {
		flex: none;
		font-size: 1.125rem;
		font-weight: 500;
	}

	section .muted {
		margin-top: 0.5rem;
		font-size: 0.9375rem;
	}
</style>
