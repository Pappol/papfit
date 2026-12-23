<script lang="ts">
	import type { Snippet } from 'svelte';
	import { errorMessage, getAlternatives, type DayMeal, type PlannedMeal } from '#lib/api.ts';
	import { formatKcal } from '#lib/format.ts';

	let {
		day,
		meal,
		busy,
		skip,
		onswap
	}: {
		day: string;
		meal: DayMeal;
		busy: boolean;
		/** The button that skips the meal, if it can be logged. */
		skip: Snippet;
		/** Without a name, the dish of the plan comes back. */
		onswap: (name: string | null) => void;
	} = $props();

	/** Longer lists make choosing harder. */
	const FEW = 5;

	let open = $state(false);
	let showAll = $state(false);
	let dishes = $state.raw<PlannedMeal[]>();
	let error = $state('');

	async function load() {
		error = '';
		try {
			dishes = await getAlternatives(day, meal.meal);
		} catch (problem) {
			error = errorMessage(problem);
		}
	}

	function toggle() {
		open = !open;
		showAll = false;
		dishes = undefined;
		if (open) load();
	}

	function choose(name: string | null) {
		if (busy) return;
		open = false;
		onswap(name);
	}

	const total = (dish: PlannedMeal) => dish.items.reduce((sum, item) => sum + item.kcal, 0);
	const foods = (dish: PlannedMeal) =>
		dish.items.map(({ food, amount }) => `${food} ${amount}`).join(' · ');
</script>

{#if meal.swapped_from}
	<p class="muted">Al posto di: {meal.swapped_from}</p>
{/if}
<div class="actions">
	<button class="quiet" aria-expanded={open} onclick={toggle}>
		{open ? 'Chiudi le alternative' : 'Cambia piatto'}
	</button>
	{#if meal.swapped_from}
		<button class="quiet" aria-disabled={busy} onclick={() => choose(null)}>
			Torna al piatto del piano
		</button>
	{/if}
	{@render skip()}
</div>
{#if open}
	{#if error}
		<div role="alert">
			<p class="danger">{error}</p>
			<button class="quiet" onclick={load}>Riprova</button>
		</div>
	{:else if !dishes}
		<p class="muted">Caricamento…</p>
	{:else}
		{const shown = $derived(showAll ? dishes : dishes.slice(0, FEW))}
		<ul>
			{#each shown as dish (dish.name)}
				<li>
					<button class="dish" aria-disabled={busy} onclick={() => choose(dish.name)}>
						<span class="name">{dish.name}</span>
						<span class="muted">{formatKcal(total(dish))}</span>
						<span class="foods muted">{foods(dish)}</span>
					</button>
				</li>
			{:else}
				<li class="muted">Per questo pasto non ci sono alternative con calorie simili.</li>
			{/each}
		</ul>
		{#if shown.length < dishes.length}
			<button class="quiet" onclick={() => (showAll = true)}>
				Mostra altri {dishes.length - shown.length}
			</button>
		{/if}
	{/if}
{/if}

<style>
	p {
		margin: 0.75rem 0 0;
		font-size: 0.875rem;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		column-gap: 1.25rem;
		margin-top: 0.5rem;
	}

	.quiet {
		font-size: 0.875rem;
	}

	ul {
		margin: 0 0 0.25rem;
		padding: 0 0 0 1rem;
		border-left: 1px solid var(--control);
		list-style: none;
	}

	li + li {
		border-top: 1px solid var(--border);
	}

	.dish {
		display: grid;
		grid-template-columns: 1fr auto;
		align-items: baseline;
		gap: 0.125rem 0.75rem;
		width: 100%;
		padding: 0.75rem 0;
		text-align: left;
	}

	.dish .muted {
		font-size: 0.8125rem;
		font-weight: 400;
	}

	.name {
		color: var(--secondary);
	}

	.foods {
		grid-column: 1 / -1;
	}
</style>
