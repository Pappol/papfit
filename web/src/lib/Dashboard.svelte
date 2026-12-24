<script lang="ts" module>
	import type { Report, TrainingDay, Weight } from '#lib/api.ts';

	export type Progress = { weight: Weight; report: Report; week: TrainingDay[] };
</script>

<script lang="ts">
	import { addDays, formatChange, formatKg, formatNumber, today } from '#lib/format.ts';
	import Icon from '#lib/Icon.svelte';
	import Meter from '#lib/Meter.svelte';

	/** How things are going: the way to the goal, and this week so far. */
	let { progress }: { progress: Progress } = $props();

	/** How long a reached milestone stays on show. */
	const CELEBRATED_DAYS = 7;

	const weight = $derived(progress.weight);
	const latest = $derived(weight.weigh_ins.at(-1));
	const first = $derived(weight.weigh_ins[0]);
	/** The goal or, without a goal, the next milestone. */
	const end = $derived(weight.milestones.at(-1));
	const next = $derived(weight.milestones.find((m) => !m.reached_on));
	const celebrated = $derived(
		weight.milestones.findLast(
			(m) => m.reached_on && m.reached_on > addDays(today(), -CELEBRATED_DAYS)
		)
	);

	/** What is done out of what was planned or logged this week. */
	const counts = $derived.by(() => {
		const { diet, sleep } = progress.report;
		const workouts = progress.week.flatMap(({ planned }) => planned ?? []);
		const done = workouts.filter(({ status }) => status === 'done').length;
		return [
			{ name: 'Pasti', value: diet.eaten_meals, max: diet.planned_meals },
			{ name: 'Attività', value: done, max: workouts.length },
			{ name: 'Notti lunghe', value: sleep?.enough_nights ?? 0, max: sleep?.nights ?? 0 }
		].filter(({ max }) => max > 0);
	});
</script>

<div class="dashboard">
	<a href="/weight">
		{#if latest && first}
			<p class="weight">
				<b>{formatChange(latest.trend_kg - first.trend_kg)}</b> kg dall'inizio
			</p>
			{#if end}
				<Meter value={Math.max(0, end.kg + end.lost_kg - latest.trend_kg)} max={end.lost_kg} />
			{/if}
			{#if celebrated}
				<p class="reached">
					<Icon name="check" size={18} />
					{celebrated.is_goal
						? 'Obiettivo raggiunto'
						: `Traguardo raggiunto: ${formatNumber(celebrated.lost_kg)} kg persi`}
				</p>
			{:else if next}
				<p>
					Mancano {formatKg(Math.max(0.1, latest.trend_kg - next.kg))} kg
					{next.is_goal ? "all'obiettivo" : 'al prossimo traguardo'}
				</p>
			{:else if end}
				<p>Hai raggiunto il tuo obiettivo</p>
			{/if}
		{:else}
			<p>Inserisci il primo peso per vedere i tuoi progressi.</p>
		{/if}
	</a>
	{#if counts.length}
		<div>
			<h2>Questa settimana</h2>
			<dl>
				{#each counts as { name, value, max } (name)}
					<div>
						<dt>{name}</dt>
						<dd>{value} <small>su {max}</small></dd>
					</div>
				{/each}
			</dl>
		</div>
	{/if}
</div>

<style>
	.dashboard {
		display: grid;
		gap: 0.875rem;
		padding-bottom: 0.875rem;
		border-bottom: 1px solid var(--border);
		font-size: 0.875rem;
	}

	a {
		text-decoration: none;
		-webkit-tap-highlight-color: transparent;
	}

	p {
		margin: 0;
		color: var(--text-muted);
	}

	.weight {
		margin-bottom: 0.5rem;
		font-size: 1rem;
	}

	b {
		margin-right: 0.125rem;
		color: var(--text);
		font-size: 2.5rem;
		font-weight: 500;
		letter-spacing: -0.04em;
		line-height: 1;
	}

	a > p:last-child:not(:first-child) {
		margin-top: 0.375rem;
	}

	.reached {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		color: var(--text);
		font-weight: 500;
	}

	.reached :global(svg) {
		color: var(--green);
	}

	h2 {
		margin-bottom: 0.25rem;
		font-size: 0.875rem;
	}

	dl {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 1rem;
		margin: 0;
	}

	dt {
		color: var(--text-muted);
		font-size: 0.8125rem;
	}

	dd {
		margin: 0;
		font-size: 1.125rem;
		font-weight: 500;
	}

	small {
		color: var(--text-muted);
		font-size: 0.8125rem;
		font-weight: 400;
	}

	@media (min-width: 56rem) {
		.dashboard {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 3rem;
			margin-bottom: 2rem;
			padding-bottom: 2rem;
		}
	}
</style>
