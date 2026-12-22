<script lang="ts">
	import {
		deleteExtra,
		errorMessage,
		getDay,
		logMeal,
		type Day,
		type DayMeal,
		type Extra,
		type MealStatus
	} from '#lib/api.ts';
	import ExtraForm from '#lib/ExtraForm.svelte';
	import { addDays, formatDay, formatKcal, MEAL_NAMES, today } from '#lib/format.ts';

	let day = $state(today());
	/** The day of the last visit, to notice when a new one has started. */
	let lastToday = today();
	let data = $state.raw<Day>();
	let busy = $state(false);
	let error = $state('');

	const left = $derived(data?.target_kcal == null ? null : data.target_kcal - data.eaten_kcal);
	const title = $derived(
		day === today() ? 'Today' : formatDay(day, { weekday: 'long', day: 'numeric', month: 'long' })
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

	async function refresh() {
		const requested = day;
		const result = await getDay(requested);
		// A slow answer must not replace the day that was opened after it.
		if (requested === day) data = result;
	}

	const load = () => run(refresh);

	function show(newDay: string) {
		day = newDay;
		data = undefined;
		load();
	}

	/** Pressing the active button again clears it. */
	const toggle = (meal: DayMeal, status: MealStatus) =>
		run(async () => {
			await logMeal(day, meal.meal, meal.status === status ? null : status);
			await refresh();
		});

	const remove = (extra: Extra) =>
		run(async () => {
			await deleteExtra(extra.id);
			await refresh();
		});

	// iOS keeps a Home Screen app in memory, so refresh when it comes back into view.
	function refreshWhenVisible() {
		if (document.visibilityState !== 'visible') return;
		if (lastToday !== today()) {
			lastToday = today();
			show(lastToday);
		} else {
			load();
		}
	}

	load();
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>{title} · Papfit</title></svelte:head>

<div class="day">
	<button class="link" aria-label="Previous day" onclick={() => show(addDays(day, -1))}>‹</button>
	<h1>{title}</h1>
	<button
		class="link"
		aria-label="Next day"
		disabled={day >= today()}
		onclick={() => show(addDays(day, 1))}
	>
		›
	</button>
</div>

{#if error}
	<section role="alert">
		<p class="danger">{error}</p>
		<button class="primary" onclick={load}>Try again</button>
	</section>
{/if}

{#if data}
	{#if data.target_kcal === null || left === null}
		<section>
			<p>There is no meal plan for this day.</p>
			<a href="/plan">Go to the meal plan</a>
		</section>
	{:else}
		<section>
			<p class="hero">{formatKcal(Math.abs(left))}</p>
			<p class="muted">{left >= 0 ? 'left' : 'over the plan'}</p>
			<progress max={data.target_kcal} value={data.eaten_kcal} aria-label="Calories eaten"
			></progress>
			<p class="muted">{formatKcal(data.eaten_kcal)} eaten of {formatKcal(data.target_kcal)}</p>
		</section>
	{/if}

	{#each data.meals as meal (meal.meal)}
		<section class={{ skipped: meal.status === 'skipped' }}>
			<div class="row">
				<h2>{MEAL_NAMES[meal.meal]}</h2>
				<span class="muted">{formatKcal(meal.kcal)}</span>
			</div>
			<p class="name">{meal.name}</p>
			<ul class="muted">
				{#each meal.items as item, i (i)}
					<li>{item.food}, {item.amount}</li>
				{/each}
			</ul>
			<div class="choice">
				<button
					aria-pressed={meal.status === 'eaten'}
					disabled={busy}
					onclick={() => toggle(meal, 'eaten')}
				>
					{meal.status === 'eaten' ? '✓ Eaten' : 'Eaten'}
				</button>
				<button
					aria-pressed={meal.status === 'skipped'}
					disabled={busy}
					onclick={() => toggle(meal, 'skipped')}
				>
					Skipped
				</button>
			</div>
		</section>
	{/each}

	<section>
		<h2>Extras</h2>
		{#each data.extras as extra (extra.id)}
			<div class="row">
				<span>{extra.name ?? 'Extra'}, {formatKcal(extra.kcal)}</span>
				<button
					class="link"
					aria-label="Delete {extra.name ?? 'extra'}, {formatKcal(extra.kcal)}"
					disabled={busy}
					onclick={() => remove(extra)}
				>
					Delete
				</button>
			</div>
		{/each}
		<p class="muted hint">
			Add anything you ate or drank outside the plan. A rough number is fine.
		</p>
		<ExtraForm {day} onsaved={load} />
	</section>
{:else if !error}
	<p class="muted">Loading…</p>
{/if}

<style>
	.day,
	.row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
	}

	.day button {
		min-width: 2.75rem;
		font-size: 1.75rem;
	}

	.hero {
		margin: 0;
		font-size: 2.5rem;
		font-weight: 700;
		line-height: 1.1;
	}

	section .muted {
		margin-block: 0;
	}

	.muted.hint {
		margin-bottom: 0.75rem;
	}

	progress {
		width: 100%;
		height: 0.5rem;
		margin-block: 0.75rem;
		accent-color: var(--accent);
	}

	h2,
	.name {
		margin: 0;
	}

	ul {
		padding-left: 1.25rem;
		font-size: 0.875rem;
	}

	.skipped .name,
	.skipped ul {
		text-decoration: line-through;
	}

	.choice {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.75rem;
		margin-top: 0.75rem;
	}

	.choice button {
		min-height: 2.75rem;
		border: 1px solid var(--border);
		border-radius: 0.5rem;
		background: none;
		color: var(--text);
		font: inherit;
	}

	.choice button[aria-pressed='true'] {
		border-color: var(--accent);
		background: var(--accent);
		color: var(--surface);
		font-weight: 600;
	}

	a {
		color: var(--accent);
	}
</style>
