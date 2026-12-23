<script lang="ts">
	import {
		getTrainingPlan,
		getTrainingWeek,
		logWorkout,
		startTrainingPlan,
		undoTrainingPlan,
		type TrainingDay,
		type TrainingStatus,
		type WorkoutStatus
	} from '#lib/api.ts';
	import AiReason from '#lib/AiReason.svelte';
	import { formatEffort, SPORT_NAMES, today, WEEKDAYS } from '#lib/format.ts';
	import Problem from '#lib/Problem.svelte';
	import { Task } from '#lib/task.svelte.ts';
	import WeekBars from '#lib/WeekBars.svelte';
	import WorkoutRow from '#lib/WorkoutRow.svelte';

	let loaded = $state.raw<{ training: TrainingStatus; week: TrainingDay[] }>();
	const task = new Task();

	const plan = $derived(loaded?.training.plan);
	const newSeason = $derived(plan && !plan.reason && plan.season !== loaded?.training.season);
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

	const start = (level: number) => save(() => startTrainingPlan(today(), level));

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
		<h1>Attività</h1>

		{#if loaded}
			{#if plan || minutes}
				<p class="figure">{minutes} <small>minuti questa settimana</small></p>
				<WeekBars week={loaded.week} />
			{/if}

			{#if !plan}
				<div class="start">
					<p class="prose">
						Poche attività brevi e gratuite: camminate ed esercizi a casa in inverno, anche la bici
						da aprile a settembre. Si comincia con poco più di un'ora a settimana.
					</p>
					<p class="prose">
						In caso di dolore al petto, problemi al cuore o alle articolazioni, chiedi prima al
						medico.
					</p>
					<button class="primary" disabled={task.busy} onclick={() => start(1)}>
						Inizia il piano attività
					</button>
				</div>
			{:else if plan.reason}
				<AiReason
					{plan}
					busy={task.busy}
					onundo={() => save(() => undoTrainingPlan(today()))}
					onstandard={() => start(plan.level)}
				/>
			{:else}
				{const { level } = $derived(plan)}
				{const suggested = $derived(loaded.training.suggested_level)}
				<div class="start">
					{#if newSeason}
						<p>
							{loaded.training.season === 'warm'
								? 'È la stagione giusta per la bici.'
								: 'Con il freddo, le camminate prendono il posto della bici.'}
						</p>
						<button class="primary" disabled={task.busy} onclick={() => start(level)}>
							Aggiorna il piano
						</button>
					{:else if suggested}
						<p>
							Nelle ultime due settimane hai completato quasi tutto il piano. Puoi fare un po' di
							più.
						</p>
						<button class="primary" disabled={task.busy} onclick={() => start(suggested)}>
							Passa al livello {suggested}
						</button>
					{/if}
				</div>
				<div class="level">
					<span>Livello {level} di {loaded.training.levels}</span>
					{#if level > 1}
						<button class="quiet" disabled={task.busy} onclick={() => start(level - 1)}>
							Più leggero
						</button>
					{/if}
					{#if level < loaded.training.levels && (newSeason || !suggested)}
						<button class="quiet" disabled={task.busy} onclick={() => start(level + 1)}>
							Più impegnativo
						</button>
					{/if}
				</div>
			{/if}
		{:else if !task.error}
			<p class="muted">Caricamento…</p>
		{/if}
	</div>

	{#if loaded && plan}
		<div>
			<h2>La tua settimana</h2>
			<p class="prose">
				Le calorie sono una stima e non aumentano quelle da mangiare. Le altre attività si
				aggiungono da <a href="/">Oggi</a>.
			</p>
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
		</div>
	{/if}
</div>

<style>
	.start {
		margin-top: 1.75rem;
	}

	.start:empty {
		display: none;
	}

	.level {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0 1.25rem;
		margin-top: 1.25rem;
		font-size: 0.9375rem;
	}

	.level span {
		margin-right: auto;
	}

	ul {
		margin: 0;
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
