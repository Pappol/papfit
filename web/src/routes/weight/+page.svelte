<script lang="ts">
	import { deleteWeighIn, getWeight, type Weight } from '#lib/api.ts';
	import { formatDate, formatKg } from '#lib/format.ts';
	import GoalForm from '#lib/GoalForm.svelte';
	import Icon from '#lib/Icon.svelte';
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
	const history = $derived(weight?.weigh_ins.toReversed() ?? []);
	const change = $derived(latest && first ? latest.trend_kg - first.trend_kg : 0);

	const showMilestones = $derived(latest && weight?.milestones.length && !editingGoal);

	async function refresh() {
		weight = await getWeight();
	}

	const load = () => task.run(refresh);

	const remove = (day: string) =>
		task.run(async () => {
			if (!confirm(`Eliminare il peso registrato in data ${formatDate(day)}?`)) return;
			await deleteWeighIn(day);
			weight = await getWeight();
		});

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

<h1>Peso</h1>

{#if weight}
	<section class="top">
		<div>
			{#if latest && first}
				<p class="figure">{formatKg(latest.trend_kg)} <small>kg di tendenza</small></p>
				<p class="prose">
					{#if weight.weekly_change_kg === null}
						La tendenza attenua le variazioni quotidiane dovute ai liquidi. Il ritmo settimanale
						appare dopo due settimane.
					{:else}
						{#if Math.abs(change) < 0.05}
							Nessuna variazione dalla prima pesata ({formatDate(first.day)}).
						{:else}
							Hai {change < 0 ? 'perso' : 'preso'} <strong>{formatKg(Math.abs(change))} kg</strong>
							dalla prima pesata ({formatDate(first.day)}).
						{/if}
						{#if Math.abs(weight.weekly_change_kg) < 0.05}
							Al momento il peso è stabile.
						{:else}
							Ora stai {weight.weekly_change_kg < 0 ? 'perdendo' : 'prendendo'}
							<strong>{formatKg(Math.abs(weight.weekly_change_kg))} kg</strong> a settimana.
						{/if}
						{#if weight.goal_forecast}
							A questo ritmo, data prevista per l'obiettivo: <strong>
								{formatDate(weight.goal_forecast)}
							</strong>.
						{/if}
					{/if}
				</p>
			{:else}
				<p class="prose">Inserisci il primo peso per iniziare a vedere la tendenza.</p>
			{/if}
		</div>
		<WeighInForm weighIns={weight.weigh_ins} onsaved={load} />
	</section>

	{#if weight.weigh_ins.length > 1}
		<section aria-label="Grafico della tendenza">
			<WeightChart weighIns={weight.weigh_ins} targetKg={weight.goal?.target_kg ?? null} />
		</section>
	{/if}

	<section>
		{#if weight.goal && !editingGoal}
			<div class="row">
				<h2>{showMilestones ? 'Traguardi' : `Obiettivo, ${formatKg(weight.goal.target_kg)} kg`}</h2>
				<button class="quiet" onclick={() => (editingGoal = true)}>Modifica obiettivo</button>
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

	{#if history.length > 0}
		<section>
			<details>
				<summary>Tutti i pesi <Icon name="down" size={20} /></summary>
				<table>
					<thead>
						<tr><th>Data</th><th>Bilancia</th><th>Tendenza</th><th></th></tr>
					</thead>
					<tbody>
						{#each history as entry (entry.day)}
							<tr>
								<td>{formatDate(entry.day)}</td>
								<td>{formatKg(entry.kg)}</td>
								<td>{formatKg(entry.trend_kg)}</td>
								<td>
									<button
										class="quiet"
										aria-label="Elimina {formatDate(entry.day)}"
										onclick={() => remove(entry.day)}
									>
										Elimina
									</button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</details>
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

	.prose strong {
		color: var(--text);
		font-weight: 500;
		white-space: nowrap;
	}

	.later {
		margin-top: 2.5rem;
	}

	.row h2 {
		margin: 0;
	}

	summary {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-height: 2.75rem;
		font-weight: 500;
		cursor: pointer;
		list-style: none;
	}

	summary::-webkit-details-marker {
		display: none;
	}

	details[open] summary :global(svg) {
		rotate: 180deg;
	}

	table {
		width: 100%;
		max-width: 36rem;
		border-collapse: collapse;
		font-size: 0.9375rem;
		font-variant-numeric: tabular-nums;
	}

	th,
	td {
		padding: 0;
		border-bottom: 1px solid var(--border);
		text-align: right;
	}

	th {
		padding-block: 0.5rem;
		color: var(--text-muted);
		font-size: 0.875rem;
		font-weight: 400;
	}

	th:first-child,
	td:first-child {
		text-align: left;
	}

	td button {
		color: var(--text-muted);
	}

	@media (min-width: 56rem) {
		.top {
			grid-template-columns: minmax(0, 7fr) minmax(0, 5fr);
			align-items: end;
			gap: 5rem;
		}
	}
</style>
