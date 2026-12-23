<script lang="ts">
	import {
		getDietPlan,
		getNextDays,
		swapMeal,
		type Day,
		type DietPlan,
		type MealKind,
		type PlannedMeal
	} from '#lib/api.ts';
	import { addDays, formatDay, formatKcal, today, WEEKDAYS, weekdayIndex } from '#lib/format.ts';
	import Icon from '#lib/Icon.svelte';
	import LinkRow from '#lib/LinkRow.svelte';
	import MealList from '#lib/MealList.svelte';
	import Problem from '#lib/Problem.svelte';
	import { isOutdated } from '#lib/plans.ts';
	import { Task } from '#lib/task.svelte.ts';

	let diet = $state.raw<DietPlan>();
	let days = $state.raw<(Day & { day: string })[]>([]);
	const task = new Task();

	async function refresh() {
		const first = today();
		const [plan, next] = await Promise.all([getDietPlan(), getNextDays(first)]);
		diet = plan;
		days = next.map((data, i) => ({ ...data, day: addDays(first, i) }));
	}

	/** Saves a change. A second tap has to wait for the first. */
	function swap(day: string, meal: MealKind, name: string | null) {
		if (task.busy) return;
		task.run(async () => {
			await swapMeal(day, meal, name);
			await refresh();
		});
	}

	function refreshWhenVisible() {
		if (document.visibilityState === 'visible') task.refresh(refresh);
	}

	const total = (meals: PlannedMeal[]) =>
		meals.flatMap((meal) => meal.items).reduce((sum, item) => sum + item.kcal, 0);

	/** Breakfasts and snacks repeat, so lunch and dinner tell the days apart. */
	const mainDishes = (meals: PlannedMeal[]) =>
		meals.filter(({ meal }) => meal === 'lunch' || meal === 'dinner').map(({ name }) => name);

	task.run(refresh);
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Piano pasti · Papfit</title></svelte:head>

<h1 class="unseen">Piano pasti, i prossimi sette giorni</h1>

<Problem {task} />

{#if diet?.plan}
	{#if isOutdated(diet)}
		<div class="news">
			<LinkRow href="/plan/calories" name="Le tue calorie sono cambiate" highlighted />
		</div>
	{/if}
	{#each days as { day, meals } (day)}
		<details>
			<summary>
				<h2>
					{day === today() ? 'Oggi' : WEEKDAYS[weekdayIndex(day)]}
					<small class="muted">{formatDay(day, { day: 'numeric', month: 'short' })}</small>
				</h2>
				<span class="muted">{formatKcal(total(meals))}</span>
				<Icon name="down" size={16} />
				<span class="dishes muted">
					{#each mainDishes(meals) as dish, i (i)}<span>{dish}</span>{/each}
				</span>
			</summary>
			<div class="meals">
				<MealList
					{day}
					{meals}
					openNext={false}
					busy={task.busy}
					onswap={(meal, name) => swap(day, meal, name)}
				/>
			</div>
		</details>
	{/each}
	<p class="prose note">
		Se cambi un piatto, vale solo per quel giorno. Pesa pasta e riso a secco, carne e pesce a crudo,
		i cibi in scatola sgocciolati.
	</p>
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

	details {
		border-bottom: 1px solid var(--border);
	}

	summary {
		display: grid;
		grid-template-columns: 1fr auto auto;
		gap: 0 0.75rem;
		padding-block: 0.75rem;
		font-weight: 400;
	}

	summary .muted {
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
		margin-top: 0.125rem;
	}

	.dishes span {
		display: block;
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
