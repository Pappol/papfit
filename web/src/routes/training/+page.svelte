<script lang="ts">
	import { getTrainingPlan, getTrainingWeek, logWorkout } from '#lib/api.ts';
	import { formatEffort, formatWeekday, SPORT_NAMES, today } from '#lib/format.ts';
	import LinkRow from '#lib/LinkRow.svelte';
	import Meter from '#lib/Meter.svelte';
	import Problem from '#lib/Problem.svelte';
	import { isNewSeason } from '#lib/plans.ts';
	import { View } from '#lib/view.svelte.ts';
	import WorkoutRow from '#lib/WorkoutRow.svelte';

	const view = new View(async () => {
		const [training, week] = await Promise.all([getTrainingPlan(), getTrainingWeek(today())]);
		return { training, week };
	});
	const { task } = view;
	const loaded = $derived(view.data);

	const plan = $derived(loaded?.training.plan);
	/** Something new to decide about the plan. */
	const news = $derived.by(() => {
		if (!loaded) return undefined;
		const { training } = loaded;
		if (isNewSeason(training)) return 'La stagione è cambiata: aggiorna il piano';
		if (plan && !plan.reason && training.suggested_level)
			return `Puoi passare al livello ${training.suggested_level}`;
	});
	const workouts = $derived(loaded?.week.flatMap(({ planned }) => planned ?? []) ?? []);
	const done = $derived(workouts.filter(({ status }) => status === 'done').length);
	/** Days of rest have nothing to show. */
	const days = $derived(
		loaded?.week.filter(({ planned, sessions }) => planned || sessions.length) ?? []
	);
</script>

<svelte:head><title>Attività · Papfit</title></svelte:head>

<Problem {task} />

<div class="columns">
	<div>
		<h1 class="unseen">Attività, questa settimana</h1>

		{#if loaded}
			{#if workouts.length}
				<p class="figure">{done} <small>su {workouts.length} attività</small></p>
				<Meter value={done} max={workouts.length} />
			{/if}

			{#if !plan}
				<div class="start">
					<p class="prose">
						Poche attività brevi e gratuite, adatte alla stagione. Si comincia con poco più di
						un'ora a settimana.
					</p>
					<a class="primary" href="/training/plan">Scegli il piano attività</a>
				</div>
			{:else if news}
				<div class="start">
					<LinkRow href="/training/plan" name={news} highlighted />
				</div>
			{/if}
		{:else if !task.error}
			<p class="muted">Caricamento…</p>
		{/if}
	</div>

	{#if days.length}
		<ul>
			{#each days as { day, planned, sessions } (day)}
				{const label = $derived(day === today() ? 'Oggi' : formatWeekday(day))}
				<li>
					{#if planned}
						<WorkoutRow
							workout={planned}
							{label}
							busy={view.busy}
							onlog={day <= today()
								? (status, minutes) => view.save(() => logWorkout(day, status, minutes))
								: undefined}
						/>
					{/if}
					{#each sessions as session (session.id)}
						<p class="session muted">
							{planned ? '' : `${label}, `}{SPORT_NAMES[session.sport]}, {formatEffort(
								session.minutes,
								session.kcal
							)}
						</p>
					{/each}
				</li>
			{/each}
		</ul>
	{/if}
</div>

<style>
	.start {
		margin-top: 1.75rem;
	}

	.figure {
		margin-bottom: 1rem;
	}

	/* Follows the summary without the space between two columns. */
	ul {
		margin: 0;
	}

	li + li {
		border-top: 1px solid var(--border);
	}

	.session {
		margin: 0;
		padding-block: 0.875rem;
		font-size: 0.875rem;
	}

	li > :global(* + .session) {
		padding-top: 0;
	}
</style>
