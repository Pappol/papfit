<script lang="ts">
	import type { DayMeal, MealKind, MealStatus } from '#lib/api.ts';
	import { formatKcal, formatStatus, MEAL_NAMES } from '#lib/format.ts';
	import LogRow from '#lib/LogRow.svelte';
	import MealItems from '#lib/MealItems.svelte';
	import MealSwap from '#lib/MealSwap.svelte';

	let {
		day,
		meals,
		busy,
		onlog,
		onswap
	}: {
		day: string;
		meals: DayMeal[];
		busy: boolean;
		/** Missing when the meals cannot be logged here. */
		onlog?: (meal: MealKind, status: MealStatus | null) => void;
		onswap: (meal: MealKind, name: string | null) => void;
	} = $props();

	/** The meals that the user opened or closed. */
	let opened = $state<Partial<Record<MealKind, boolean>>>({});
</script>

<ul class="meals">
	{#each meals as planned (planned.meal)}
		{const { meal, name, kcal, items, status } = $derived(planned)}
		{const open = $derived(opened[meal] ?? false)}
		<li>
			<LogRow
				{name}
				about="{MEAL_NAMES[meal]}{status === 'skipped' ? '' : `, ${formatKcal(kcal)}`}{status
					? `, ${formatStatus(meal, status)}`
					: ''}"
				status={status === 'eaten' ? 'done' : status}
				{open}
				{busy}
				doneLabel="Mangiato"
				skipLabel="Salta questo pasto"
				ontoggle={() => (opened[meal] = !open)}
				onlog={onlog && ((status) => onlog(meal, status === 'done' ? 'eaten' : status))}
			>
				{#snippet children(skip)}
					<MealItems {items} />
					{#if status}
						{@render skip()}
					{:else}
						<MealSwap {day} meal={planned} {busy} {skip} onswap={(name) => onswap(meal, name)} />
					{/if}
				{/snippet}
			</LogRow>
		</li>
	{/each}
</ul>

<style>
	.meals {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li + li {
		border-top: 1px solid var(--border);
	}
</style>
