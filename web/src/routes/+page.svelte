<script lang="ts">
	import {
		addExtra,
		deleteExtra,
		getDay,
		getQuickExtras,
		getSleep,
		getTrainingDay,
		logMeal,
		swapMeal,
		type Day,
		type Extra,
		type MealKind,
		type MealStatus,
		type Night,
		type QuickExtra,
		type TrainingDay
	} from '#lib/api.ts';
	import DayBar from '#lib/DayBar.svelte';
	import ExtraForm from '#lib/ExtraForm.svelte';
	import { addDays, formatDay, formatKcal, formatNumber, today } from '#lib/format.ts';
	import MealList from '#lib/MealList.svelte';
	import PeriodHeader from '#lib/PeriodHeader.svelte';
	import Problem from '#lib/Problem.svelte';
	import QuickExtras from '#lib/QuickExtras.svelte';
	import SleepSection from '#lib/SleepSection.svelte';
	import { source } from '#lib/source.svelte.ts';
	import { Task } from '#lib/task.svelte.ts';
	import TrainingSection from '#lib/TrainingSection.svelte';

	let day = $state(today());
	/** The day of the last visit, to notice when a new one has started. */
	let lastToday = today();
	/** Stays on screen, dimmed, while another day loads. */
	let loaded = $state.raw<{ day: string; data: Day; training: TrainingDay; night?: Night }>();
	/** The last deleted extra, to be able to put it back. */
	let deleted = $state.raw<Extra>();
	/** Loaded once a visit, because buttons that move after a tap make the next tap miss. */
	let quickExtras = $state.raw<QuickExtra[]>([]);
	const task = new Task();

	/** Portions are rounded, so eating exactly the plan can end slightly above the target. */
	const ROUNDING_KCAL = 50;

	const capitalise = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

	const current = $derived(loaded?.day === day);
	const data = $derived(current || !task.error ? loaded?.data : undefined);
	const left = $derived(data?.target_kcal == null ? null : data.target_kcal - data.eaten_kcal);
	const title = $derived(
		day === today()
			? 'Oggi'
			: day === addDays(today(), -1)
				? 'Ieri'
				: capitalise(formatDay(day, { weekday: 'long' }))
	);
	const date = $derived(formatDay(day, { day: 'numeric', month: 'long' }));

	async function refresh() {
		const requested = day;
		const [data, training, sleep] = await Promise.all([
			getDay(requested),
			getTrainingDay(requested),
			getSleep()
		]);
		const night = sleep.nights.find((night) => night.day === requested);
		// A slow answer must not replace the day that was opened after it.
		if (requested === day) loaded = { day: requested, data, training, night };
	}

	const load = () => task.run(refresh);

	function show(newDay: string) {
		day = newDay;
		deleted = undefined;
		task.clear();
		load();
	}

	/** Saves a change to the day on screen. A second tap has to wait for the first. */
	function save(change: (day: string) => Promise<void>) {
		if (task.busy) return;
		const changed = day;
		let saved = false;
		task.run(async () => {
			// Trying again after only the refresh failed must not add the same thing twice.
			if (!saved) await change(changed);
			saved = true;
			await refresh();
		});
	}

	const log = (meal: MealKind, status: MealStatus | null) =>
		save((day) => logMeal(day, meal, status));

	const swap = (meal: MealKind, name: string | null) => save((day) => swapMeal(day, meal, name));

	const add = ({ name, kcal }: QuickExtra) => save((day) => addExtra(day, name, kcal));

	const remove = (extra: Extra) =>
		save(async () => {
			await deleteExtra(extra.id);
			deleted = extra;
		});

	const putBack = (extra: Extra) =>
		save(async (day) => {
			await addExtra(day, extra.name ?? '', extra.kcal);
			deleted = undefined;
		});

	// iOS keeps a Home Screen app in memory, so refresh when it comes back into view.
	function refreshWhenVisible() {
		if (document.visibilityState !== 'visible') return;
		if (lastToday !== today()) {
			lastToday = today();
			show(lastToday);
		} else {
			task.refresh(refresh);
		}
	}

	load();
	// Without them, the form below still works.
	getQuickExtras().then(
		(extras) => (quickExtras = extras),
		() => {}
	);
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>{title}, {date} · Papfit</title></svelte:head>

<Problem {task} />

<div class="columns">
	<div>
		<PeriodHeader
			{title}
			subtitle={date}
			previousLabel="Giorno precedente"
			nextLabel="Giorno successivo"
			onprevious={() => show(addDays(day, -1))}
			onnext={day < today() ? () => show(addDays(day, 1)) : undefined}
		/>

		{#if data}
			<div class={{ stale: !current }}>
				{#if data.target_kcal === null || left === null}
					{#if data.eaten_kcal > 0}
						<p class="figure">
							{formatNumber(data.eaten_kcal)} <small>kcal mangiate</small>
						</p>
					{/if}
					<p class="prose">Per questo giorno non c'è un piano pasti.</p>
					<p><a href="/plan">Vai al piano pasti</a></p>
					{#if day === today() && !source.isExample}
						<p><a href="/status">Prova con dati di esempio</a></p>
					{/if}
				{:else}
					<p class="figure">
						{#if left < 0 && left >= -ROUNDING_KCAL}
							{formatNumber(data.eaten_kcal)} <small>kcal, come da piano</small>
						{:else}
							{formatNumber(Math.abs(left))}
							<small>kcal {left >= 0 ? 'rimaste' : 'in più'}</small>
						{/if}
					</p>
					<DayBar {data} target={data.target_kcal} />
				{/if}
				<p class="links">
					<a href="/report">Report settimanale</a>
					<a href="/patterns">Abitudini</a>
				</p>
			</div>
		{:else if !task.error}
			<p class="muted">Caricamento…</p>
		{/if}
	</div>

	{#if data}
		<div class={['details', { stale: !current }]} inert={!current}>
			{#if loaded}
				{#key loaded.day}
					<SleepSection day={loaded.day} night={loaded.night} onsaved={load} />
				{/key}
			{/if}

			{#if data.meals.length}
				<section>
					<h2>Pasti</h2>
					{#key loaded?.day}
						<MealList
							day={loaded?.day ?? day}
							meals={data.meals}
							openNext={loaded?.day === today()}
							busy={task.busy}
							onlog={log}
							onswap={swap}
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
				{:else}
					<p class="prose">
						Tutto quello che mangi o bevi fuori dal piano. Va bene anche una stima.
					</p>
				{/if}
				<div role="status">
					{#if deleted}
						{const extra = $derived(deleted)}
						<p class="deleted muted">
							Hai eliminato: {extra.name ?? 'extra'}, {formatKcal(extra.kcal)}.
							<button class="quiet" aria-disabled={task.busy} onclick={() => putBack(extra)}>
								Annulla
							</button>
						</p>
					{/if}
				</div>
				{#if quickExtras.length}
					<QuickExtras extras={quickExtras} busy={task.busy} onadd={add} />
				{/if}
				<ExtraForm {day} onsaved={load} />
			</section>

			{#if loaded}
				{#key loaded.day}
					<TrainingSection training={loaded.training} busy={task.busy} {save} />
				{/key}
			{/if}
		</div>
	{/if}
</div>

<style>
	/* A quick answer never shows this. */
	.stale {
		opacity: 0.4;
		transition: opacity 150ms 200ms;
	}

	.figure + .prose {
		margin-top: 1rem;
	}

	.links {
		display: flex;
		gap: 1.5rem;
		margin: 0.75rem 0 0;
		color: var(--text-muted);
		font-size: 0.875rem;
		line-height: 2.75rem;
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
