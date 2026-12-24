<script lang="ts">
	import {
		addExtra,
		deleteExtra,
		getDay,
		getQuickExtras,
		logMeal,
		swapMeal,
		type Extra,
		type QuickExtra
	} from '#lib/api.ts';
	import { DayView } from '#lib/day.svelte.ts';
	import DayHeader from '#lib/DayHeader.svelte';
	import ExtraForm from '#lib/ExtraForm.svelte';
	import FoodSearch from '#lib/FoodSearch.svelte';
	import { formatKcal, formatLeft } from '#lib/format.ts';
	import MealList from '#lib/MealList.svelte';
	import Meter from '#lib/Meter.svelte';
	import Problem from '#lib/Problem.svelte';
	import QuickExtras from '#lib/QuickExtras.svelte';

	const view = new DayView(getDay);
	const { task, save } = view;
	/** The last deleted extra, to be able to put it back on its day. */
	let deleted = $state.raw<{ day: string; extra: Extra }>();
	/** Loaded once a visit, because buttons that move after a tap make the next tap miss. */
	let quickExtras = $state.raw<QuickExtra[]>([]);
	/** Whether the form for an extra is open. */
	let addingExtra = $state(false);

	async function extraSaved() {
		await view.load();
		addingExtra = false;
	}

	const add = ({ name, kcal }: QuickExtra) => save((day) => addExtra(day, name, kcal));

	const remove = (extra: Extra) =>
		save(async (day) => {
			await deleteExtra(extra.id);
			deleted = { day, extra };
		});

	const putBack = (extra: Extra) =>
		save(async (day) => {
			await addExtra(day, extra.name ?? '', extra.kcal);
			deleted = undefined;
		});

	// Without them, the form still works.
	getQuickExtras().then(
		(extras) => (quickExtras = extras),
		() => {}
	);
</script>

<svelte:document onvisibilitychange={() => view.visited()} />

<div class="narrow">
	<DayHeader day={view.day} title="Cibo" />

	<Problem {task} />

	{#if view.loaded && view.isCurrent}
		{const { day, data } = $derived(view.loaded)}
		{#if data.target_kcal !== null}
			{const [kcal, words] = $derived(formatLeft(data))}
			<p class="figure">{kcal} <small>{words}</small></p>
			<Meter value={data.eaten_kcal} max={data.target_kcal} />
			<p class="total muted">
				{formatKcal(data.eaten_kcal)} su {formatKcal(data.target_kcal)}
			</p>
		{:else}
			<p class="prose">Per questo giorno non c'è un piano pasti.</p>
			<a class="action" href="/plan">Vai al piano pasti</a>
		{/if}

		{#if data.meals.length}
			<section>
				<h2>Pasti</h2>
				{#key day}
					<MealList
						{day}
						meals={data.meals}
						busy={task.busy}
						onlog={(meal, status) => save((day) => logMeal(day, meal, status))}
						onswap={(meal, name) => save((day) => swapMeal(day, meal, name))}
					/>
				{/key}
			</section>
		{/if}

		<section>
			<h2>Extra</h2>
			{#if data.extras.length}
				<ul>
					{#each data.extras as extra (extra.id)}
						<li>
							<span>{extra.name ?? 'Extra'}</span>
							<span class="muted">{formatKcal(extra.kcal)}</span>
							<button
								class="quiet"
								aria-label="Elimina {extra.name ?? 'extra'}, {formatKcal(extra.kcal)}"
								aria-disabled={task.busy}
								onclick={() => remove(extra)}
							>
								Elimina
							</button>
						</li>
					{/each}
				</ul>
			{/if}
			<div role="status">
				{#if deleted?.day === day}
					{const { extra } = $derived(deleted)}
					<p class="deleted muted">
						Hai eliminato: {extra.name ?? 'extra'}, {formatKcal(extra.kcal)}.
						<button class="quiet" aria-disabled={task.busy} onclick={() => putBack(extra)}>
							Annulla
						</button>
					</p>
				{/if}
			</div>
			{#key day}
				<FoodSearch busy={task.busy} onadd={add} />
			{/key}
			<QuickExtras
				extras={quickExtras}
				busy={task.busy}
				open={addingExtra}
				onadd={add}
				ontoggle={() => (addingExtra = !addingExtra)}
			/>
			{#if addingExtra}<ExtraForm {day} onsaved={extraSaved} />{/if}
		</section>
	{:else if !task.error}
		<p class="muted">Caricamento…</p>
	{/if}
</div>

<style>
	.figure {
		margin-bottom: 1rem;
	}

	.total {
		margin-top: 0.5rem;
		font-size: 0.875rem;
	}

	h2 {
		margin-bottom: 0.25rem;
	}

	ul {
		margin: 0 0 1rem;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	li > :first-child {
		flex: 1;
		min-width: 0;
		overflow-wrap: anywhere;
	}

	li > :not(:first-child) {
		flex: none;
	}

	.deleted button {
		margin-left: 0.5rem;
	}
</style>
