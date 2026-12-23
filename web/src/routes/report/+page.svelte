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
		const month = (day: string) => formatDay(day, { month: 'long' });
		const from = formatDay(monday, { day: 'numeric' });
		const to = formatDay(sunday, { day: 'numeric', month: 'long' });
		return month(monday) === month(sunday) ? `${from} – ${to}` : `${from} ${month(monday)} – ${to}`;
	});

	const isEmpty = $derived.by(() => {
		if (!report) return false;
		const { weight, diet, training, sleep } = report;
		const logged = diet.eaten_meals + diet.skipped_meals + diet.extras + training.minutes;
		return !weight && !sleep && logged === 0;
	});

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

{#snippet row(name: string, value: string)}
	<div class="row">
		<dt>{name}</dt>
		<dd>{value}</dd>
	</div>
{/snippet}

<div class="columns">
	<div>
		<PeriodHeader
			title="Report settimanale"
			subtitle={inProgress ? `${dates}, in corso` : dates}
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
					<p class="prose">Rispetto all'ultima pesata prima di questa settimana.</p>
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
		{const { weight, diet, training, sleep } = $derived(report)}
		<div class={{ stale: !current }}>
			{#if weight}
				<section>
					<h2>Peso</h2>
					<dl>
						{@render row('Tendenza', `${formatKg(weight.trend_kg)} kg`)}
						{#if weight.to_goal_kg !== null}
							{@render row("Mancano all'obiettivo", `${formatKg(weight.to_goal_kg)} kg`)}
						{/if}
					</dl>
				</section>
			{/if}
			<section>
				<h2>Pasti</h2>
				<dl>
					{#if diet.planned_meals}
						{@render row('Mangiati dal piano', `${diet.eaten_meals} di ${diet.planned_meals}`)}
						{@render row('Saltati', String(diet.skipped_meals))}
					{/if}
					{@render row(
						'Extra',
						diet.extras ? `${diet.extras}, ${formatKcal(diet.extras_kcal)}` : 'nessuno'
					)}
					{#if diet.average_kcal !== null && diet.average_target_kcal !== null}
						{@render row('Media al giorno', formatKcal(diet.average_kcal))}
						{@render row('Obiettivo al giorno', formatKcal(diet.average_target_kcal))}
					{/if}
				</dl>
				{#if diet.planned_meals}
					<p class="prose">
						{diet.complete_days
							? `La media conta solo i giorni con tutti i pasti segnati: ${diet.complete_days}.`
							: 'La media compare quando segni tutti i pasti di almeno un giorno.'}
					</p>
				{/if}
			</section>
			<section>
				<h2>Attività</h2>
				<dl>
					{#if training.planned}
						{@render row('Fatte dal piano', `${training.done} di ${training.planned}`)}
					{/if}
					{@render row('Tempo totale', `${training.minutes} min`)}
					{#if training.kcal}
						{@render row('Consumo stimato', formatKcal(training.kcal))}
					{/if}
				</dl>
			</section>
			{#if sleep}
				<section>
					<h2>Sonno</h2>
					<dl>
						{@render row('Media a notte', formatDuration(sleep.average_minutes))}
						{@render row(
							`Notti di almeno ${formatDuration(sleep.min_minutes)}`,
							`${sleep.enough_nights} di ${sleep.nights}`
						)}
						{@render row('Soddisfazione media', `${formatNumber(sleep.average_quality)} su 5`)}
					</dl>
				</section>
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

	dl {
		margin: 0;
	}

	.row {
		padding-block: 0.625rem;
	}

	dt {
		color: var(--text-muted);
	}

	dd {
		margin: 0;
		font-weight: 500;
		text-align: right;
	}

	dl + .prose {
		margin-top: 0.75rem;
	}
</style>
