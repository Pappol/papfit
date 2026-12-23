<script lang="ts">
	import type { PlannedMeal } from '#lib/api.ts';

	let { items }: { items: PlannedMeal['items'] } = $props();
</script>

<ul>
	{#each items as item, i (i)}
		<li><b>{item.amount}</b> <span>{item.food}</span></li>
	{/each}
</ul>

<style>
	ul {
		display: grid;
		grid-template-columns: minmax(3.25rem, max-content) 1fr;
		gap: 0.375rem 1rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: grid;
		grid-column: 1 / -1;
		grid-template-columns: subgrid;
	}

	b {
		font-weight: 500;
		font-variant-numeric: tabular-nums;
	}
</style>
