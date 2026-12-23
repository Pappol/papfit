<script lang="ts">
	import {
		getTrainingPlan,
		getTrainingWeek,
		logWorkout,
		type TrainingDay,
		type TrainingStatus,
		type WorkoutStatus
	} from '#lib/api.ts';
	import { formatEffort, SPORT_NAMES, today, WEEKDAYS } from '#lib/format.ts';
	import LinkRow from '#lib/LinkRow.svelte';
	import Problem from '#lib/Problem.svelte';
	import { isNewSeason } from '#lib/plans.ts';
	import { Task } from '#lib/task.svelte.ts';
	import WeekBars from '#lib/WeekBars.svelte';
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
	const minutes = $derived(
		loaded?.week.reduce(
			(sum, { planned, sessions }) =>
				sum + (planned?.done_minutes ?? 0) + sessions.reduce((sum, s) => sum + s.minutes, 0),
			0
		)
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
			{#if plan || minutes}
				<p class="figure">{minutes} <small>minuti questa settimana</small></p>
				<WeekBars week={loaded.week} />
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

	{#if loaded && plan}
		<div>
			<h2>Giorno per giorno</h2>
			<ul>
				{#each loaded.week as { day, planned, sessions }, i (day)}
					{const label = $derived(day === today() ? 'Oggi' : WEEKDAYS[i])}
					<li>
						{#if planned}
							<WorkoutRow
								workout={planned}
								{label}
								busy={task.busy}
								onlog={day <= today() ? (status, minutes) => log(day, status, minutes) : undefined}
							/>
						{:else}
							<p class="rest muted">{label}, riposo</p>
						{/if}
						{#each sessions as session (session.id)}
							<p class="session muted">
								{SPORT_NAMES[session.sport]}, {formatEffort(session.minutes, session.kcal)}
							</p>
						{/each}
					</li>
				{/each}
			</ul>
			<p class="prose">
				Le calorie sono una stima e non aumentano quelle da mangiare. Le altre attività si
				aggiungono da <a href="/">Oggi</a>.
			</p>
		</div>
	{/if}
</div>

<style>
	.start {
		margin-top: 1.75rem;
	}

	ul {
		margin: 0 0 1.25rem;
		padding: 0;
		list-style: none;
	}

	li {
		border-top: 1px solid var(--border);
	}

	.rest,
	.session {
		margin: 0;
		padding-block: 0.875rem;
		font-size: 0.875rem;
	}

	.session {
		padding-top: 0;
	}
</style>
