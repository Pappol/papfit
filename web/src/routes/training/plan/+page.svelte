<script lang="ts">
	import {
		getTrainingPlan,
		startTrainingPlan,
		undoTrainingPlan,
		type TrainingStatus
	} from '#lib/api.ts';
	import AiReason from '#lib/AiReason.svelte';
	import { today } from '#lib/format.ts';
	import Problem from '#lib/Problem.svelte';
	import { isNewSeason } from '#lib/plans.ts';
	import { Task } from '#lib/task.svelte.ts';

	let training = $state.raw<TrainingStatus>();
	const task = new Task();

	async function refresh() {
		training = await getTrainingPlan();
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

	function refreshWhenVisible() {
		if (document.visibilityState === 'visible') task.refresh(refresh);
	}

	task.run(refresh);
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Piano attività · Papfit</title></svelte:head>

<h1 class="unseen">Piano attività</h1>

<Problem {task} />

{#if training}
	{const { plan, levels, suggested_level: suggested } = $derived(training)}
	{const newSeason = $derived(isNewSeason(training))}
	{#if plan?.reason}
		<AiReason
			{plan}
			busy={task.busy}
			onundo={() => save(() => undoTrainingPlan(today()))}
			onstandard={() => start(plan.level)}
		/>
	{:else if plan}
		{const { level } = $derived(plan)}
		<section>
			<p class="figure">{level} <small>livello, su {levels}</small></p>
			{#if newSeason}
				<p>
					{training.season === 'warm'
						? 'È la stagione giusta per la bici.'
						: 'Con il freddo, le camminate prendono il posto della bici.'}
				</p>
				<button class="primary" disabled={task.busy} onclick={() => start(level)}>
					Aggiorna il piano
				</button>
			{:else if suggested}
				<p>
					Nelle ultime due settimane hai completato quasi tutto il piano. Puoi fare un po' di più.
				</p>
				<button class="primary" disabled={task.busy} onclick={() => start(suggested)}>
					Passa al livello {suggested}
				</button>
			{/if}
			<div class="level">
				{#if level > 1}
					<button class="quiet" disabled={task.busy} onclick={() => start(level - 1)}>
						Più leggero
					</button>
				{/if}
				{#if level < levels && (newSeason || !suggested)}
					<button class="quiet" disabled={task.busy} onclick={() => start(level + 1)}>
						Più impegnativo
					</button>
				{/if}
			</div>
		</section>
	{/if}
	<section>
		{#if !plan}
			<p class="prose">
				Poche attività brevi e gratuite: camminate ed esercizi a casa in inverno, anche la bici da
				aprile a settembre. Si comincia con poco più di un'ora a settimana.
			</p>
		{/if}
		<p class="prose">
			In caso di dolore al petto, problemi al cuore o alle articolazioni, chiedi prima al medico.
		</p>
		{#if !plan}
			<button class="primary" disabled={task.busy} onclick={() => start(1)}>
				Inizia il piano attività
			</button>
		{/if}
	</section>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}

<style>
	.figure {
		margin-bottom: 1.25rem;
	}

	.level {
		display: flex;
		flex-wrap: wrap;
		gap: 0 1.5rem;
		margin-top: 0.5rem;
	}
</style>
