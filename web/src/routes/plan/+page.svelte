<script lang="ts">
	import {
		errorMessage,
		getDietPlan,
		startStandardPlan,
		type DietPlan,
		type PlannedMeal
	} from '#lib/api.ts';
	import BodyForm from '#lib/BodyForm.svelte';
	import { formatDate, formatKcal, MEAL_NAMES, today } from '#lib/format.ts';

	const WEEKDAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];

	let diet = $state.raw<DietPlan>();
	let editingBody = $state(false);
	let busy = $state(false);
	let error = $state('');

	const todayIndex = (new Date().getDay() + 6) % 7;
	/** Smaller differences are not worth new portions after every weigh-in. */
	const ADJUST_FROM_KCAL = 50;
	const outdated = $derived(
		diet?.plan &&
			diet.needs &&
			Math.abs(diet.plan.target_kcal - diet.needs.target_kcal) >= ADJUST_FROM_KCAL
	);

	async function run(action: () => Promise<void>) {
		busy = true;
		try {
			await action();
			error = '';
		} catch (problem) {
			error = errorMessage(problem);
		} finally {
			busy = false;
		}
	}

	const load = () =>
		run(async () => {
			diet = await getDietPlan();
		});

	const start = () =>
		run(async () => {
			await startStandardPlan(today());
			diet = await getDietPlan();
		});

	async function bodySaved() {
		await load();
		editingBody = false;
	}

	const total = (meals: PlannedMeal[]) =>
		meals.flatMap((meal) => meal.items).reduce((sum, item) => sum + item.kcal, 0);

	load();
</script>

<svelte:head><title>Meal plan · Papfit</title></svelte:head>

<h1>Meal plan</h1>

{#if error}
	<section role="alert">
		<p class="danger">{error}</p>
		<button class="primary" onclick={load}>Try again</button>
	</section>
{/if}

{#if diet}
	<section>
		<h2>Your daily calories</h2>
		{#if diet.needs}
			<p class="hero">{formatKcal(diet.needs.target_kcal)}</p>
			<p class="muted">
				You use about {formatKcal(diet.needs.maintenance_kcal)} a day. This is an estimate from your weight,
				height, age, sex and activity, and not medical advice. Ask a doctor first if you are pregnant
				or breastfeeding, or have a medical condition.
			</p>
		{:else if diet.body}
			<p>
				Your weight, height and target weight are needed too. <a href="/weight">Enter them</a>
			</p>
		{/if}
		{#if !diet.body || editingBody}
			<BodyForm body={diet.body} onsaved={bodySaved} />
		{:else}
			<button class="link" onclick={() => (editingBody = true)}>Change details</button>
		{/if}
	</section>

	{#if diet.needs && (!diet.plan || outdated)}
		<section>
			{#if diet.plan}
				<p>
					Your plan is for {formatKcal(diet.plan.target_kcal)}. You can adjust the portions to your
					new number. Days you already logged stay as they are.
				</p>
			{:else}
				<p>Start with a standard week of simple Italian meals, with portions for your calories.</p>
			{/if}
			<button class="primary" disabled={busy} onclick={start}>
				{diet.plan ? 'Adjust the plan' : 'Start the standard plan'}
			</button>
		</section>
	{/if}

	{#if diet.plan}
		<p class="muted">
			Since {formatDate(diet.plan.starts_on)}. Pasta and rice are weighed dry, meat and fish raw,
			and tins drained.
		</p>
		{#each diet.plan.week as meals, i (i)}
			<section>
				<details open={i === todayIndex}>
					<summary>
						{WEEKDAYS[i]} <span class="muted">{formatKcal(total(meals))}</span>
					</summary>
					<dl>
						{#each meals as meal (meal.meal)}
							<dt>{MEAL_NAMES[meal.meal]}: {meal.name}</dt>
							{#each meal.items as item, j (j)}
								<dd class="muted">{item.food}, {item.amount}</dd>
							{/each}
						{/each}
					</dl>
				</details>
			</section>
		{/each}
	{/if}
{:else if !error}
	<p class="muted">Loading…</p>
{/if}

<style>
	.hero {
		margin: 0;
		font-size: 2.5rem;
		font-weight: 700;
		line-height: 1.1;
	}

	a {
		color: var(--accent);
	}

	button.link {
		padding: 0;
	}

	summary {
		min-height: 2.75rem;
		font-weight: 600;
		line-height: 2.75rem;
	}

	summary .muted {
		float: right;
		font-weight: 400;
	}

	dl {
		margin: 0;
	}

	dt {
		margin-top: 0.75rem;
	}

	dd {
		margin: 0;
		font-size: 0.875rem;
	}
</style>
