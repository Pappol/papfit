<script lang="ts">
	import {
		getDietPlan,
		getNextDays,
		startStandardPlan,
		swapMeal,
		undoDietPlan,
		type Day,
		type DietPlan,
		type MealKind,
		type PlannedMeal
	} from '#lib/api.ts';
	import BodyForm from '#lib/BodyForm.svelte';
	import {
		addDays,
		formatDate,
		formatDay,
		formatKcal,
		formatNumber,
		formatStatus,
		MEAL_NAMES,
		today,
		WEEKDAYS,
		weekdayIndex
	} from '#lib/format.ts';
	import Icon from '#lib/Icon.svelte';
	import AiReason from '#lib/AiReason.svelte';
	import MealItems from '#lib/MealItems.svelte';
	import MealSwap from '#lib/MealSwap.svelte';
	import Problem from '#lib/Problem.svelte';
	import { Task } from '#lib/task.svelte.ts';

	let diet = $state.raw<DietPlan>();
	let days = $state.raw<(Day & { day: string })[]>([]);
	let editingBody = $state(false);
	const task = new Task();

	/** Smaller differences are not worth new portions after every weigh-in. */
	const ADJUST_FROM_KCAL = 50;
	const outdated = $derived(
		diet?.plan &&
			!diet.plan.reason &&
			diet.needs &&
			Math.abs(diet.plan.target_kcal - diet.needs.target_kcal) >= ADJUST_FROM_KCAL
	);

	async function refresh() {
		const first = today();
		const [plan, next] = await Promise.all([getDietPlan(), getNextDays(first)]);
		diet = plan;
		days = next.map((data, i) => ({ ...data, day: addDays(first, i) }));
	}

	const load = () => task.run(refresh);

	/** Saves a change. A second tap has to wait for the first. */
	function save(change: () => Promise<void>) {
		if (task.busy) return;
		task.run(async () => {
			await change();
			await refresh();
		});
	}

	const start = () => save(() => startStandardPlan(today()));

	const undo = () => save(() => undoDietPlan(today()));

	const swap = (day: string, meal: MealKind, name: string | null) =>
		save(() => swapMeal(day, meal, name));

	function refreshWhenVisible() {
		if (document.visibilityState === 'visible') task.refresh(refresh);
	}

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

<svelte:document onvisibilitychange={refreshWhenVisible} />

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
							nuovo valore. I pasti già segnati restano come sono, i piatti cambiati tornano quelli
							del piano.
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
			<div class="row">
				<h2>I prossimi sette giorni</h2>
				<a href="/shopping">Lista della spesa</a>
			</div>
			<p class="prose">
				Data di inizio del piano: {formatDate(diet.plan.starts_on)}. Se cambi un piatto, vale solo
				per quel giorno. Pesa pasta e riso a secco, carne e pesce a crudo, i cibi in scatola
				sgocciolati.
			</p>
			{#each days as { day, meals }, i (day)}
				<details open={i === 0}>
					<summary>
						<span class="weekday">
							{WEEKDAYS[weekdayIndex(day)]}
							<small class="muted">{formatDay(day, { day: 'numeric', month: 'short' })}</small>
							{#if day === today()}<span class="today">Oggi</span>{/if}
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
							<p class="muted">
								{MEAL_NAMES[meal.meal]}, {formatKcal(meal.kcal)}{meal.status
									? `, ${formatStatus(meal.meal, meal.status)}`
									: ''}
							</p>
							<MealItems items={meal.items} />
							{#if !meal.status}
								<MealSwap
									{day}
									{meal}
									busy={task.busy}
									onswap={(name) => swap(day, meal.meal, name)}
								/>
							{/if}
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

	.row a {
		flex: none;
		font-size: 0.875rem;
		line-height: 2.75rem;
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

	.weekday small {
		margin-left: 0.25rem;
		font-weight: 400;
	}

	.today {
		margin-left: 0.375rem;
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

	.meal > p {
		margin-bottom: 0.5rem;
		font-size: 0.875rem;
	}
</style>
