<script lang="ts">
	import type { DayMeal, MealKind, MealStatus } from '#lib/api.ts';
	import { formatKcal, formatStatus, MEAL_NAMES } from '#lib/format.ts';
	import Icon from '#lib/Icon.svelte';
	import MealItems from '#lib/MealItems.svelte';

	let {
		meals,
		openNext,
		busy,
		onlog
	}: {
		meals: DayMeal[];
		/** Whether to show the ingredients of the next meal without a tap. */
		openNext: boolean;
		busy: boolean;
		onlog: (meal: MealKind, status: MealStatus | null) => void;
	} = $props();

	/** The meals that the user opened or closed. */
	let opened = $state<Partial<Record<MealKind, boolean>>>({});

	// A meal that was forgotten earlier in the day is not the next one.
	function findNext() {
		if (!openNext) return undefined;
		const lastLogged = meals.findLastIndex((meal) => meal.status);
		return (meals[lastLogged + 1] ?? meals.find((meal) => !meal.status))?.meal;
	}

	// Found once a visit, because a list that moves after a tick makes the next tap miss.
	let next = $state(findNext());

	function visited() {
		if (document.visibilityState === 'visible') next = findNext();
	}
</script>

<svelte:document onvisibilitychange={visited} />

<ul class="meals">
	{#each meals as { meal, name, kcal, items, status } (meal)}
		{const open = $derived(opened[meal] ?? meal === next)}
		<li class={status}>
			<div class="head">
				<button
					class="name"
					aria-expanded={open}
					aria-controls="{meal}-details"
					onclick={() => (opened[meal] = !open)}
				>
					<span class="dish">{name}</span>
					<span class="about">
						{MEAL_NAMES[meal]}{status === 'skipped' ? '' : `, ${formatKcal(kcal)}`}{status
							? `, ${formatStatus(meal, status)}`
							: ''}
						<Icon name="down" size={14} />
					</span>
				</button>
				{#if status === 'skipped'}
					<button
						class="quiet"
						aria-label="Annulla il salto: {name}"
						aria-disabled={busy}
						onclick={() => onlog(meal, null)}
					>
						Annulla
					</button>
				{/if}
				<button
					class="tick"
					aria-label="Mangiato: {name}"
					aria-pressed={status === 'eaten'}
					aria-disabled={busy}
					onclick={() => onlog(meal, status === 'eaten' ? null : 'eaten')}
				>
					<span class="ring">
						{#if status === 'eaten'}<Icon name="check" size={20} />{/if}
					</span>
				</button>
			</div>
			<div class="details" id="{meal}-details" hidden={!open}>
				<MealItems {items} />
				{#if status !== 'skipped'}
					<button class="quiet muted" aria-disabled={busy} onclick={() => onlog(meal, 'skipped')}>
						Salta questo pasto
					</button>
				{/if}
			</div>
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

	.head {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.name {
		flex: 1;
		min-width: 0;
		padding: 0.875rem 0;
		text-align: left;
	}

	.dish {
		display: block;
		font-size: 1.0625rem;
		line-height: 1.35;
	}

	.about {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		margin-top: 0.125rem;
		color: var(--text-muted);
		font-size: 0.875rem;
		font-weight: 400;
	}

	.about :global(svg) {
		transition: transform 150ms;
	}

	[aria-expanded='true'] .about :global(svg) {
		transform: rotate(180deg);
	}

	.eaten .dish,
	.skipped .dish {
		color: var(--text-muted);
		font-weight: 400;
	}

	.skipped .dish {
		text-decoration: line-through;
	}

	/* The ring lines up with the edge of the page, and the area to tap is larger. */
	.tick {
		flex: none;
		display: grid;
		place-items: center;
		width: 3rem;
		height: 3rem;
		margin-right: -0.5rem;
		padding: 0;
		border-radius: 50%;
	}

	.ring {
		box-sizing: border-box;
		display: grid;
		place-items: center;
		width: 2rem;
		height: 2rem;
		border: 1.5px solid var(--control);
		border-radius: 50%;
		color: var(--background);
		transition: background-color 150ms;
	}

	.eaten .ring {
		border-color: var(--green);
		background: var(--green);
	}

	.skipped .ring {
		border-style: dashed;
	}

	/* Saving is usually instant, so only a slow answer dims the buttons. */
	button[aria-disabled='true'] {
		opacity: 0.45;
		transition: opacity 150ms 300ms;
	}

	.details {
		padding-bottom: 0.5rem;
	}

	.details .quiet {
		margin-top: 0.5rem;
		font-size: 0.875rem;
	}

	.details:has(> :only-child) {
		padding-bottom: 1.25rem;
	}
</style>
