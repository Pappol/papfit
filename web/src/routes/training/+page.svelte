<script lang="ts">
	import {
		getTrainingPlan,
		getTrainingWeek,
		logWorkout,
		type TrainingDay,
		type TrainingStatus,
		type WorkoutStatus
	} from '#lib/api.ts';
	import { formatEffort, SPORT_NAMES, today, WEEKDAYS, weekdayIndex } from '#lib/format.ts';
	import LinkRow from '#lib/LinkRow.svelte';
	import Meter from '#lib/Meter.svelte';
	import Problem from '#lib/Problem.svelte';
	import { isNewSeason } from '#lib/plans.ts';
	import { Task } from '#lib/task.svelte.ts';
	import WorkoutRow from '#lib/WorkoutRow.svelte';

	let loaded = $state.raw<{ training: TrainingStatus; week: TrainingDay[] }>();
	const task = new Task();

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

	async function refresh() {
		const [training, week] = await Promise.all([getTrainingPlan(), getTrainingWeek(today())]);
		loaded = { training, week };
	}

	/** Saves a change. A second tap has to wait for the first. */
	function save(change: () => Promise<void>) {
		if (task.busy) return;
		task.run(async () => {
			await change();
			await refresh();
		});
	}

	const log = (day: string, status: WorkoutStatus | null, minutes?: number) =>
		save(() => logWorkout(day, status, minutes));

	function refreshWhenVisible() {
		if (document.visibilityState === 'visible') task.refresh(refresh);
	}

	task.run(refresh);
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Attività · Papfit</title></svelte:head>

<Problem {task} />

<div class="columns">
	<div>
		<h1 class="unseen">Attività, questa settimana</h1>

		{#if loaded}
			{#if workouts.length}
				<p class="figure">{done} <small>su {workouts.length} attività</small></p>
				<div class="meter"><Meter value={done} max={workouts.length} /></div>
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
				{const label = $derived(day === today() ? 'Oggi' : WEEKDAYS[weekdayIndex(day)])}
				<li>
					{#if planned}
						<WorkoutRow
							workout={planned}
							{label}
							busy={task.busy}
							onlog={day <= today() ? (status, minutes) => log(day, status, minutes) : undefined}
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

	.meter {
		margin-top: 1rem;
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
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
