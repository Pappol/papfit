<script lang="ts">
	import { ApiError, deleteWeighIn, getWeight, type Weight } from '#lib/api.ts';
	import { formatChange, formatDate, formatKg } from '#lib/format.ts';
	import GoalForm from '#lib/GoalForm.svelte';
	import WeighInForm from '#lib/WeighInForm.svelte';
	import WeightChart from '#lib/WeightChart.svelte';

	let weight = $state.raw<Weight>();
	let error = $state('');
	let editingGoal = $state(false);

	const latest = $derived(weight?.weigh_ins.at(-1));
	const first = $derived(weight?.weigh_ins[0]);
	const history = $derived(weight?.weigh_ins.toReversed() ?? []);
	const nextMilestone = $derived(weight?.milestones.find((m) => !m.reached_on));
	const reached = $derived(weight?.milestones.filter((m) => m.reached_on).toReversed() ?? []);

	async function run(action: () => Promise<void>) {
		try {
			await action();
			error = '';
		} catch (problem) {
			error = problem instanceof ApiError ? problem.message : 'Something went wrong.';
		}
	}

	const load = () =>
		run(async () => {
			weight = await getWeight();
		});

	const remove = (day: string) =>
		run(async () => {
			if (!confirm(`Delete the weight for ${formatDate(day)}?`)) return;
			await deleteWeighIn(day);
			weight = await getWeight();
		});

	async function goalSaved() {
		await load();
		editingGoal = false;
	}

	// iOS keeps a Home Screen app in memory, so refresh when it comes back into view.
	function refreshWhenVisible() {
		if (document.visibilityState === 'visible') load();
	}

	load();
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Weight · Papfit</title></svelte:head>

<h1>Weight</h1>

{#if error}
	<section role="alert">
		<p class="danger">{error}</p>
		<button class="primary" onclick={load}>Try again</button>
	</section>
{/if}

{#if weight}
	{#if latest && first}
		<section>
			<p class="hero">{formatKg(latest.trend_kg)} <small>kg</small></p>
			<p class="muted">Your trend, which smooths out daily changes in body water.</p>
			<dl>
				<div>
					<dt>Since {formatDate(first.day)}</dt>
					<dd>{formatChange(latest.trend_kg - first.trend_kg)} kg</dd>
				</div>
				<div>
					<dt>Per week</dt>
					<dd>
						{weight.weekly_change_kg === null
							? 'After two weeks'
							: `${formatChange(weight.weekly_change_kg)} kg`}
					</dd>
				</div>
				{#if weight.goal_forecast}
					<div>
						<dt>Goal at this pace</dt>
						<dd>{formatDate(weight.goal_forecast)}</dd>
					</div>
				{/if}
			</dl>
		</section>
	{/if}

	<section>
		<h2>Add a weight</h2>
		<WeighInForm weighIns={weight.weigh_ins} onsaved={load} />
	</section>

	{#if weight.weigh_ins.length > 1}
		<section>
			<h2>Trend</h2>
			<WeightChart weighIns={weight.weigh_ins} targetKg={weight.goal?.target_kg ?? null} />
		</section>
	{/if}

	<section>
		<h2>Goal</h2>
		{#if weight.goal && !editingGoal}
			<div class="row">
				<span>{formatKg(weight.goal.target_kg)} kg</span>
				<button onclick={() => (editingGoal = true)}>Change</button>
			</div>
		{:else}
			<GoalForm goal={weight.goal} onsaved={goalSaved} />
		{/if}
	</section>

	{#if weight.milestones.length > 0}
		<section>
			<h2>Milestones</h2>
			{#if nextMilestone && latest}
				<p>
					Next: <strong>{formatKg(nextMilestone.lost_kg)} kg lost</strong>{nextMilestone.is_goal
						? ', your goal'
						: ''}. {formatKg(latest.trend_kg - nextMilestone.kg)} kg to go.
				</p>
			{/if}
			<ul>
				{#each reached as milestone (milestone.kg)}
					<li>
						<span>
							✓ {formatKg(milestone.lost_kg)} kg lost{milestone.is_goal ? ', your goal' : ''}
						</span>
						<span class="muted">{formatDate(milestone.reached_on!)}</span>
					</li>
				{/each}
			</ul>
		</section>
	{/if}

	{#if history.length > 0}
		<section>
			<details>
				<summary>All weights</summary>
				<table>
					<thead>
						<tr><th>Date</th><th>Scale</th><th>Trend</th><th></th></tr>
					</thead>
					<tbody>
						{#each history as entry (entry.day)}
							<tr>
								<td>{formatDate(entry.day)}</td>
								<td>{formatKg(entry.kg)}</td>
								<td>{formatKg(entry.trend_kg)}</td>
								<td>
									<button
										aria-label="Delete {formatDate(entry.day)}"
										onclick={() => remove(entry.day)}
									>
										Delete
									</button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</details>
		</section>
	{/if}
{:else if !error}
	<p class="muted">Loading…</p>
{/if}

<style>
	.hero {
		margin: 0;
		font-size: 3rem;
		font-weight: 700;
		line-height: 1.1;
	}

	.hero small {
		font-size: 1.25rem;
		font-weight: 400;
	}

	dl {
		display: flex;
		flex-wrap: wrap;
		gap: 0.75rem 2rem;
		margin: 0;
	}

	dt {
		color: var(--text-muted);
		font-size: 0.875rem;
	}

	dd {
		margin: 0;
		font-weight: 600;
	}

	.row,
	li {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		padding-block: 0.375rem;
	}

	.row button,
	td button {
		min-height: 2.75rem;
		border: 0;
		background: none;
		color: var(--accent);
		font: inherit;
	}

	summary {
		min-height: 2.75rem;
		font-weight: 600;
		line-height: 2.75rem;
	}

	table {
		width: 100%;
		border-collapse: collapse;
		font-variant-numeric: tabular-nums;
	}

	th,
	td {
		border-top: 1px solid var(--border);
		text-align: right;
	}

	th {
		padding-block: 0.5rem;
		color: var(--text-muted);
		font-weight: 400;
	}

	th:first-child,
	td:first-child {
		text-align: left;
	}
</style>
