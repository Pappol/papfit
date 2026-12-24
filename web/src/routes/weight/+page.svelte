<script lang="ts">
	import { getWeight } from '#lib/api.ts';
	import { formatChange, formatDate, formatKg } from '#lib/format.ts';
	import LinkRow from '#lib/LinkRow.svelte';
	import Problem from '#lib/Problem.svelte';
	import { View } from '#lib/view.svelte.ts';
	import WeighInForm from '#lib/WeighInForm.svelte';
	import WeightChart from '#lib/WeightChart.svelte';

	const view = new View(getWeight);
	const { task } = view;
	const weight = $derived(view.data);

	const latest = $derived(weight?.weigh_ins.at(-1));
	const first = $derived(weight?.weigh_ins[0]);
	const change = $derived(latest && first ? latest.trend_kg - first.trend_kg : 0);
</script>

<svelte:head><title>Peso · Papfit</title></svelte:head>

<Problem {task} />

<h1 class="unseen">Peso</h1>

{#if weight}
	<section class="top">
		{#if latest}
			<p class="figure">{formatKg(latest.trend_kg)} <small>kg di tendenza</small></p>
		{:else}
			<p class="prose">Inserisci il primo peso per iniziare a vedere la tendenza.</p>
		{/if}
		<WeighInForm weighIns={weight.weigh_ins} onsaved={view.load} />
	</section>

	{#if weight.weigh_ins.length > 1}
		<section>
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
			{#if weight.weekly_change_kg === null}
				<p class="prose">Il ritmo settimanale appare dopo due settimane.</p>
			{/if}
			<WeightChart weighIns={weight.weigh_ins} targetKg={weight.goal?.target_kg ?? null} />
		</section>
	{/if}

	<section class="links">
		{#if weight.goal}
			<LinkRow
				href="/weight/goal"
				name="Obiettivo e traguardi"
				value="{formatKg(weight.goal.target_kg)} kg"
			/>
		{:else}
			<LinkRow href="/weight/goal" name="Imposta un obiettivo" highlighted />
		{/if}
		{#if weight.weigh_ins.length}
			<LinkRow
				href="/weight/history"
				name="Tutte le pesate"
				value={String(weight.weigh_ins.length)}
			/>
		{/if}
	</section>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}

<style>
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

	.stats + :global(*) {
		margin-top: 1.5rem;
	}

	@media (min-width: 56rem) {
		.top {
			grid-template-columns: minmax(0, 7fr) minmax(0, 5fr);
			align-items: end;
			gap: 5rem;
		}
	}
</style>
