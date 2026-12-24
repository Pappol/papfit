<script lang="ts">
	import { getWeight, type Weight } from '#lib/api.ts';
	import BackLink from '#lib/BackLink.svelte';
	import { formatKg } from '#lib/format.ts';
	import GoalForm from '#lib/GoalForm.svelte';
	import Problem from '#lib/Problem.svelte';
	import { Task } from '#lib/task.svelte.ts';
	import WeightMilestones from '#lib/WeightMilestones.svelte';

	let weight = $state.raw<Weight>();
	let editing = $state(false);
	const task = new Task();

	const latest = $derived(weight?.weigh_ins.at(-1));

	async function refresh() {
		weight = await getWeight();
	}

	async function saved() {
		await task.run(refresh);
		editing = false;
	}

	function refreshWhenVisible() {
		if (document.visibilityState === 'visible') task.refresh(refresh);
	}

	task.run(refresh);
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Obiettivo · Papfit</title></svelte:head>

<BackLink href="/weight" name="Peso" />
<h1>Obiettivo</h1>

<Problem {task} />

{#if weight}
	{const { goal, milestones } = $derived(weight)}
	<section>
		{#if goal && !editing}
			<div class="row">
				<p class="figure">{formatKg(goal.target_kg)} <small>kg</small></p>
				<button class="quiet" aria-label="Modifica l'obiettivo" onclick={() => (editing = true)}>
					Modifica
				</button>
			</div>
		{:else}
			{#if !goal}
				<p class="prose">Con un obiettivo vedi tutto il percorso e quando puoi arrivarci.</p>
			{/if}
			<GoalForm {goal} onsaved={saved} oncancel={goal ? () => (editing = false) : undefined} />
		{/if}
	</section>
	{#if latest && milestones.length && !editing}
		<section>
			<h2>Traguardi</h2>
			<WeightMilestones {milestones} trendKg={latest.trend_kg} />
		</section>
	{/if}
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}
