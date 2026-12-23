<script lang="ts">
	import {
		getDietPlan,
		startStandardPlan,
		undoDietPlan,
		type DietPlan,
		type PlannedMeal
	} from '#lib/api.ts';
	import BodyForm from '#lib/BodyForm.svelte';
	import {
		formatDate,
		formatKcal,
		formatNumber,
		MEAL_NAMES,
		today,
		WEEKDAYS,
		weekdayIndex
	} from '#lib/format.ts';
	import Icon from '#lib/Icon.svelte';
	import AiReason from '#lib/AiReason.svelte';
	import MealItems from '#lib/MealItems.svelte';
	import Problem from '#lib/Problem.svelte';
	import { Task } from '#lib/task.svelte.ts';

	let diet = $state.raw<DietPlan>();
	let editingBody = $state(false);
	const task = new Task();

	const todayIndex = weekdayIndex(today());
	/** Smaller differences are not worth new portions after every weigh-in. */
	const ADJUST_FROM_KCAL = 50;
	const outdated = $derived(
		diet?.plan &&
			!diet.plan.reason &&
			diet.needs &&
			Math.abs(diet.plan.target_kcal - diet.needs.target_kcal) >= ADJUST_FROM_KCAL
	);

	const load = () =>
		task.run(async () => {
			diet = await getDietPlan();
		});

	const start = () =>
		task.run(async () => {
			await startStandardPlan(today());
			diet = await getDietPlan();
		});

	const undo = () =>
		task.run(async () => {
			await undoDietPlan(today());
			diet = await getDietPlan();
		});

	async function bodySaved() {
		await load();
		editingBody = false;
	}

	const total = (meals: PlannedMeal[]) =>
		meals.flatMap((meal) => meal.items).reduce((sum, item) => sum + item.kcal, 0);

	/** Breakfasts and snacks repeat, so lunch and dinner tell the days apart. */
	const mainDishes = (meals: PlannedMeal[]) =>
		meals.filter(({ meal }) => meal === 'lunch' || meal === 'dinner').map(({ name }) => name);

	load();
</script>

<svelte:head><title>Piano pasti · Papfit</title></svelte:head>

<Problem {task} />

<div class="columns">
	<div>
		<h1>Piano pasti</h1>

		{#if diet}
			{#if diet.needs}
				<p class="figure">
					{formatNumber(
						Math.round(diet.plan?.reason ? diet.plan.target_kcal : diet.needs.target_kcal)
					)} <small>kcal al giorno</small>
				</p>
				<p class="prose">
					Consumi circa {formatKcal(diet.needs.maintenance_kcal)} al giorno, una stima basata su peso,
					altezza, età, sesso e attività. Non è un consiglio medico. Chiedi prima al medico in caso di
					gravidanza, allattamento o problemi di salute.
				</p>
			{:else if diet.body}
				<p class="prose">
					Per calcolare le tue calorie giornaliere servono anche peso, altezza e peso obiettivo.
				</p>
				<p><a href="/weight">Inseriscili</a></p>
			{:else}
				<p class="prose">Inserisci alcuni dati per calcolare le tue calorie giornaliere.</p>
			{/if}

			{#if diet.needs && (!diet.plan || outdated)}
				<div class="start">
					{#if diet.plan}
						<p>
							Il tuo piano è da {formatKcal(diet.plan.target_kcal)}. Puoi adattare le porzioni al
							nuovo valore. I pasti già segnati restano come sono.
						</p>
					{:else}
						<p>
							Una settimana standard di piatti italiani semplici, con porzioni adatte alle tue
							calorie.
						</p>
					{/if}
					<button class="primary" disabled={task.busy} onclick={start}>
						{diet.plan ? 'Adatta il piano' : 'Inizia il piano standard'}
					</button>
				</div>
			{/if}

			{#if diet.plan?.reason}
				<AiReason plan={diet.plan} busy={task.busy} onundo={undo} onstandard={start} />
			{/if}

			{#if !diet.body || editingBody}
				<BodyForm
					body={diet.body}
					onsaved={bodySaved}
					oncancel={diet.body ? () => (editingBody = false) : undefined}
				/>
			{:else}
				<button class="quiet" onclick={() => (editingBody = true)}>Modifica i dati</button>
			{/if}
		{:else if !task.error}
			<p class="muted">Caricamento…</p>
		{/if}
	</div>

	{#if diet?.plan}
		<div class="week">
			<h2>La tua settimana</h2>
			<p class="prose">
				Data di inizio: {formatDate(diet.plan.starts_on)}. Pesa pasta e riso a secco, carne e pesce
				a crudo, i cibi in scatola sgocciolati.
			</p>
			{#each diet.plan.week as meals, i (i)}
				<details open={i === todayIndex}>
					<summary>
						<span class="weekday">
							{WEEKDAYS[i]}{#if i === todayIndex}<span class="today">Oggi</span>{/if}
						</span>
						<span class="muted">{formatKcal(total(meals))}</span>
						<Icon name="down" size={16} />
						<span class="dishes muted">
							{#each mainDishes(meals) as dish, j (j)}<span>{dish}</span>{/each}
						</span>
					</summary>
					{#each meals as meal (meal.meal)}
						<div class="meal">
							<h3>{meal.name}</h3>
							<p class="muted">{MEAL_NAMES[meal.meal]}, {formatKcal(total([meal]))}</p>
							<MealItems items={meal.items} />
						</div>
					{/each}
				</details>
			{/each}
		</div>
	{/if}
</div>

<style>
	.figure + .prose {
		margin-top: 1.25rem;
	}

	.start {
		margin-block: 1.75rem 0.75rem;
	}

	h2 {
		margin-bottom: 0.25rem;
	}

	details {
		border-top: 1px solid var(--border);
	}

	summary {
		display: grid;
		grid-template-columns: 1fr auto auto;
		align-items: center;
		column-gap: 0.75rem;
		padding-block: 0.875rem;
		cursor: pointer;
		list-style: none;
		-webkit-tap-highlight-color: transparent;
	}

	summary::-webkit-details-marker {
		display: none;
	}

	summary .muted {
		font-size: 0.875rem;
	}

	summary :global(svg) {
		color: var(--text-muted);
		transition: transform 150ms;
	}

	[open] summary :global(svg) {
		transform: rotate(180deg);
	}

	.weekday {
		font-size: 1.0625rem;
		font-weight: 500;
	}

	.today {
		margin-left: 0.625rem;
		padding: 0.125rem 0.5rem;
		border-radius: 0.375rem;
		background: var(--secondary);
		color: var(--background);
		font-size: 0.75rem;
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

	.meal {
		padding-bottom: 1.5rem;
	}

	h3 {
		margin: 0;
		font-size: 1rem;
		font-weight: 500;
	}

	.meal p {
		margin-bottom: 0.5rem;
		font-size: 0.875rem;
	}
</style>
