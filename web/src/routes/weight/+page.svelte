<script lang="ts">
	import { getWeight, type Weight } from '#lib/api.ts';
	import { formatChange, formatDate, formatKg } from '#lib/format.ts';
	import GoalForm from '#lib/GoalForm.svelte';
	import Icon from '#lib/Icon.svelte';
	import LinkRow from '#lib/LinkRow.svelte';
	import Problem from '#lib/Problem.svelte';
	import { Task } from '#lib/task.svelte.ts';
	import WeighInForm from '#lib/WeighInForm.svelte';
	import WeightChart from '#lib/WeightChart.svelte';
	import WeightMilestones from '#lib/WeightMilestones.svelte';

	let weight = $state.raw<Weight>();
	const task = new Task();
	let editingGoal = $state(false);

	const latest = $derived(weight?.weigh_ins.at(-1));
	const first = $derived(weight?.weigh_ins[0]);
	const change = $derived(latest && first ? latest.trend_kg - first.trend_kg : 0);

	const showMilestones = $derived(latest && weight?.milestones.length && !editingGoal);

	async function refresh() {
		weight = await getWeight();
	}

	const load = () => task.run(refresh);

	async function goalSaved() {
		await load();
		editingGoal = false;
	}

	// iOS keeps a Home Screen app in memory, so refresh when it comes back into view.
	function refreshWhenVisible() {
		if (document.visibilityState === 'visible') task.refresh(refresh);
	}

	load();
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Peso · Papfit</title></svelte:head>

<Problem {task} />

<h1 class="unseen">Peso</h1>

{#if weight}
	<section class="top">
		<div>
			{#if latest && first}
				<p class="figure">{formatKg(latest.trend_kg)} <small>kg di tendenza</small></p>
			{:else}
				<p class="prose">Inserisci il primo peso per iniziare a vedere la tendenza.</p>
			{/if}
		</div>
		<WeighInForm weighIns={weight.weigh_ins} onsaved={load} />
	</section>

	{#if weight.weigh_ins.length > 1}
		<section>
			<h2>Andamento</h2>
			{#if first}
				<dl class="stats">
					<div>
						<dt>Dall'inizio</dt>
						<dd>{formatChange(change)} kg</dd>
					</div>
					{#if weight.weekly_change_kg !== null}
						<div>
							<dt>A settimana</dt>
							<dd>{formatChange(weight.weekly_change_kg)} kg</dd>
						</div>
					{/if}
					{#if weight.goal_forecast}
						<div>
							<dt>Arrivo previsto</dt>
							<dd>{formatDate(weight.goal_forecast)}</dd>
						</div>
					{/if}
				</dl>
			{/if}
			{#if weight.weekly_change_kg === null}
				<p class="prose">Il ritmo settimanale appare dopo due settimane.</p>
			{/if}
			<WeightChart weighIns={weight.weigh_ins} targetKg={weight.goal?.target_kg ?? null} />
			<details>
				<summary>Che cos'è la tendenza <Icon name="down" size={16} /></summary>
				<p class="prose">
					È il peso senza gli alti e bassi di ogni giorno, dovuti soprattutto ai liquidi. Guarda
					questa, non la singola pesata.
				</p>
			</details>
		</section>
	{/if}

	<section>
		{#if weight.goal && !editingGoal}
			<div class="row">
				<h2>{showMilestones ? 'Traguardi' : `Obiettivo, ${formatKg(weight.goal.target_kg)} kg`}</h2>
				<button
					class="quiet"
					aria-label="Modifica l'obiettivo"
					onclick={() => (editingGoal = true)}
				>
					Modifica
				</button>
			</div>
		{:else}
			<h2>Obiettivo</h2>
			{#if !weight.goal}
				<p class="prose">
					Imposta un obiettivo per vedere tutto il percorso e quando puoi raggiungerlo.
				</p>
			{/if}
			<GoalForm
				goal={weight.goal}
				onsaved={goalSaved}
				oncancel={weight.goal ? () => (editingGoal = false) : undefined}
			/>
		{/if}
		{#if latest && showMilestones}
			{#if !weight.goal}<h2 class="later">Traguardi</h2>{/if}
			<WeightMilestones milestones={weight.milestones} trendKg={latest.trend_kg} />
		{/if}
	</section>

	{#if weight.weigh_ins.length}
		<section>
			<LinkRow
				href="/weight/history"
				name="Tutte le pesate"
				value={String(weight.weigh_ins.length)}
			/>
		</section>
	{/if}
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}

<style>
	h1 + section {
		padding-top: 0;
		border-top: 0;
	}

	.top {
		display: grid;
		gap: 1.5rem;
	}

	.figure {
		margin-bottom: 1rem;
	}

	.prose {
		margin-bottom: 0;
	}

	h2 + .prose {
		margin-bottom: 1rem;
	}

	.stats + :global(*) {
		margin-top: 1.5rem;
	}

	details {
		margin-top: 1rem;
	}

	.later {
		margin-top: 2.5rem;
	}

	.row h2 {
		margin: 0;
	}

	@media (min-width: 56rem) {
		.top {
			grid-template-columns: minmax(0, 7fr) minmax(0, 5fr);
			align-items: end;
			gap: 5rem;
		}
	}
</style>
