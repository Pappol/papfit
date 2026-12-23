<script lang="ts">
	import type { Day } from '#lib/api.ts';
	import { formatKcal, formatNumber, formatStatus, MEAL_NAMES } from '#lib/format.ts';

	let { data, target }: { data: Day; target: number } = $props();

	const GAP = 3;
	const KINDS = [
		['eaten', 'Pasti mangiati'],
		['extra', 'Extra'],
		['planned', 'Ancora da mangiare']
	] as const;

	// What was eaten comes first, so that the space from there to the target is what is left.
	// Skipped meals add no calories, and the list of meals shows them.
	const groups = $derived.by(() => {
		const meals = (status: 'eaten' | null) =>
			data.meals.filter((m) => m.status === status).map((m) => ({ id: m.meal, kcal: m.kcal }));
		const parts = { eaten: meals('eaten'), extra: data.extras, planned: meals(null) };
		return KINDS.map(([kind, name]) => ({
			kind,
			name,
			parts: parts[kind],
			kcal: parts[kind].reduce((sum, part) => sum + part.kcal, 0)
		})).filter((group) => group.kcal > 0);
	});
	const segments = $derived.by(() => {
		let start = 0;
		return groups.flatMap(({ kind, parts }) =>
			parts.map(({ id, kcal }) => {
				const segment = { id, kind, kcal, start };
				start += kcal;
				return segment;
			})
		);
	});
	const scale = $derived(
		Math.max(
			target,
			groups.reduce((sum, group) => sum + group.kcal, 0)
		)
	);
	const percent = (kcal: number) => `${(kcal / scale) * 100}%`;

	const description = $derived(
		[
			`Obiettivo ${formatKcal(target)}`,
			...data.meals.map(
				(meal) =>
					`${MEAL_NAMES[meal.meal]} ${meal.status ? formatStatus(meal.meal, meal.status) : 'ancora da mangiare'}, ${formatKcal(meal.kcal)}`
			),
			...data.extras.map((extra) => `Extra, ${formatKcal(extra.kcal)}`)
		].join('. ')
	);
</script>

<div class="bar" role="img" aria-label={description}>
	<div class="track">
		{#each segments as { id, kind, kcal, start } (id)}
			<span
				class={kind}
				style:left={percent(start)}
				style:width="calc({percent(kcal)} - {start + kcal < scale ? GAP : 0}px)"
			></span>
		{/each}
	</div>
	<div class="mark" style:left={percent(target)}></div>
	<div class="target" style:width={percent(target)}>Obiettivo {formatKcal(target)}</div>
</div>
<ul>
	{#each groups as { kind, name, kcal } (kind)}
		<li><i class={kind}></i>{name} <b>{formatNumber(kcal)}</b></li>
	{/each}
</ul>

<style>
	.bar {
		position: relative;
		margin-top: 1.75rem;
	}

	.track {
		position: relative;
		height: 3.5rem;
		overflow: hidden;
		border-radius: 0.625rem;
		box-shadow: inset 0 0 0 1px var(--border);
	}

	.track span {
		position: absolute;
		top: 0;
		box-sizing: border-box;
		height: 100%;
		min-width: 2px;
		border-radius: 2px;
		transition:
			left 200ms,
			width 200ms,
			background-color 200ms;
	}

	.eaten {
		background: var(--orange);
	}

	.extra {
		background: var(--secondary);
	}

	.planned {
		background: var(--subtle);
		box-shadow: inset 0 0 0 1px var(--control);
	}

	.mark {
		position: absolute;
		top: -0.375rem;
		width: 2px;
		height: 4.25rem;
		margin-left: -2px;
		border-radius: 1px;
		background: var(--text);
		transition: left 200ms;
	}

	.target {
		min-width: max-content;
		margin-top: 0.625rem;
		font-size: 0.875rem;
		text-align: right;
	}

	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 1.25rem;
		margin: 0.75rem 0 0;
		padding: 0;
		color: var(--text-muted);
		font-size: 0.875rem;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		gap: 0.375rem;
	}

	i {
		box-sizing: border-box;
		width: 0.75rem;
		height: 0.75rem;
		border-radius: 2px;
	}

	b {
		color: var(--text);
		font-weight: 500;
	}
</style>
