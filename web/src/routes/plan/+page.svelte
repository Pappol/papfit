<script lang="ts">
	import { getDietPlan, getNextDays, swapMeal, type PlannedMeal } from '#lib/api.ts';
	import { addDays, formatDay, formatDayName, today } from '#lib/format.ts';
	import Icon from '#lib/Icon.svelte';
	import LinkRow from '#lib/LinkRow.svelte';
	import MealList from '#lib/MealList.svelte';
	import Problem from '#lib/Problem.svelte';
	import { isOutdated } from '#lib/plans.ts';
	import { View } from '#lib/view.svelte.ts';

	const view = new View(async () => {
		const first = today();
		const [diet, next] = await Promise.all([getDietPlan(), getNextDays(first)]);
		return { diet, days: next.map((data, i) => ({ ...data, day: addDays(first, i) })) };
	});
	const { task } = view;
	const diet = $derived(view.data?.diet);
	const days = $derived(view.data?.days ?? []);
	/** Today and tomorrow are what the user cooks or shops for next. */
	const OPEN_DAYS = 2;
	/** The days that the user opened or closed. */
	let opened = $state<Record<string, boolean>>({});

	/** Breakfasts and snacks repeat, so lunch and dinner tell the days apart. */
	const mainDishes = (meals: PlannedMeal[]) =>
		meals
			.filter(({ meal }) => meal === 'lunch' || meal === 'dinner')
			.map(({ name }) => name)
			.join(' · ');
</script>

<svelte:head><title>Piano pasti · Papfit</title></svelte:head>

<h1 class="unseen">Piano pasti, i prossimi sette giorni</h1>

<Problem {task} />

{#if diet?.plan}
	{#if isOutdated(diet)}
		<div class="news">
			<LinkRow href="/plan/calories" name="Le tue calorie sono cambiate" highlighted />
		</div>
	{/if}
	{#each days as { day, meals }, i (day)}
		<details
			class="day"
			bind:open={() => opened[day] ?? i < OPEN_DAYS, (open) => (opened[day] = open)}
		>
			<summary>
				<h2>
					{formatDayName(day)}
					<small class="muted">{formatDay(day, { day: 'numeric', month: 'short' })}</small>
				</h2>
				<Icon name="down" size={16} />
				<span class="dishes muted">{mainDishes(meals)}</span>
			</summary>
			<div class="meals">
				<MealList
					{day}
					{meals}
					busy={view.busy}
					onswap={(meal, name) => view.save(() => swapMeal(day, meal, name))}
				/>
			</div>
		</details>
	{/each}
	<details class="note">
		<summary>Come pesare gli ingredienti <Icon name="down" size={16} /></summary>
		<p class="prose">Pasta e riso a secco, carne e pesce a crudo, i cibi in scatola sgocciolati.</p>
	</details>
{:else if diet}
	<p class="prose">
		Una settimana di piatti italiani semplici, con porzioni adatte alle tue calorie.
	</p>
	<a class="primary" href="/plan/calories">Prepara il piano pasti</a>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}

<style>
	.news {
		margin-bottom: 1rem;
	}

	.day {
		border-bottom: 1px solid var(--border);
	}

	.day summary {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 0 0.75rem;
		padding-block: 0.75rem;
		font-weight: 400;
	}

	.day summary .muted {
		font-size: 0.875rem;
	}

	h2 {
		margin: 0;
		font-size: 1.0625rem;
		font-weight: 500;
	}

	h2 small {
		margin-left: 0.25rem;
		font-weight: 400;
	}

	.dishes {
		grid-column: 1 / -1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	[open] h2 {
		font-size: 1.25rem;
		font-weight: 600;
	}

	/* The open day names every dish below. */
	[open] .dishes {
		display: none;
	}

	.meals {
		margin-bottom: 0.5rem;
		padding-left: 1rem;
		border-left: 1px solid var(--control);
	}

	.note {
		margin-top: 1.25rem;
	}
</style>
