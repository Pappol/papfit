<script lang="ts">
	import { errorMessage, getSleep, saveSleepMinimum, type Sleep } from '#lib/api.ts';
	import {
		addDays,
		formatDuration,
		formatNumber,
		formatRest,
		parseDuration,
		today
	} from '#lib/format.ts';
	import LinkRow from '#lib/LinkRow.svelte';
	import Problem from '#lib/Problem.svelte';
	import SleepChart from '#lib/SleepChart.svelte';
	import SleepForm from '#lib/SleepForm.svelte';
	import { Task } from '#lib/task.svelte.ts';

	let sleep = $state.raw<Sleep>();
	const task = new Task();

	let currentDay = $state(today());
	let day = $state(today());
	let editing = $state(false);

	let editingMinimum = $state(false);
	let hours = $state('');
	let minutes = $state('');
	let minimumError = $state('');

	const night = $derived(sleep?.nights.find((n) => n.day === day));
	/** The last seven days. */
	const recent = $derived(sleep?.nights.filter((n) => n.day > addDays(currentDay, -7)) ?? []);
	const enough = $derived(recent.filter((n) => n.minutes >= (sleep?.min_minutes ?? 0)).length);

	const average = (values: number[]) => values.reduce((sum, v) => sum + v, 0) / values.length;

	async function refresh() {
		sleep = await getSleep();
	}

	const load = () => task.run(refresh);

	async function saved() {
		await load();
		editing = false;
	}

	function editMinimum(current: number) {
		hours = String(Math.floor(current / 60));
		minutes = String(current % 60);
		minimumError = '';
		editingMinimum = true;
	}

	async function submitMinimum(event: SubmitEvent) {
		event.preventDefault();
		const total = parseDuration(hours, minutes);
		if (total === null) {
			minimumError = 'Inserisci ore e minuti come numeri, per esempio 7 e 30.';
			return;
		}
		try {
			await saveSleepMinimum(total);
			editingMinimum = false;
			await load();
		} catch (problem) {
			minimumError = errorMessage(problem);
		}
	}

	// The app can stay open overnight, and a new night must not land on yesterday unnoticed.
	function refreshWhenVisible() {
		if (document.visibilityState !== 'visible') return;
		if (day === currentDay) day = today();
		currentDay = today();
		task.refresh(refresh);
	}

	load();
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Sonno · Papfit</title></svelte:head>

<Problem {task} />

<h1 class="unseen">Sonno, ultimi sette giorni</h1>

{#if sleep}
	<section class="top">
		<div>
			{#if recent.length}
				<p class="figure">
					{formatDuration(average(recent.map((n) => n.minutes)))}
				</p>
				<p class="muted">Media degli ultimi 7 giorni</p>
				<dl class="stats">
					<div>
						<dt>Notti di almeno {formatDuration(sleep.min_minutes)}</dt>
						<dd>{enough} su {recent.length}</dd>
					</div>
					<div>
						<dt>Soddisfazione</dt>
						<dd>{formatNumber(average(recent.map((n) => n.quality)))} su 5</dd>
					</div>
				</dl>
			{:else}
				<p class="prose">Segna una notte per vedere quanto e come dormi.</p>
			{/if}
		</div>
		<div>
			<label class="date">
				{day === currentDay ? 'Notte finita oggi,' : 'Notte finita in data'}
				<input
					type="date"
					aria-label="Giorno del risveglio"
					required
					max={currentDay}
					bind:value={day}
					onchange={() => (editing = false)}
				/>
			</label>
			{#if night && !editing}
				<div class="row">
					<span>{formatRest(night)}</span>
					<button class="quiet" onclick={() => (editing = true)}>Modifica</button>
				</div>
			{:else if day}
				{#key day}
					<SleepForm
						{day}
						{night}
						onsaved={saved}
						oncancel={night ? () => (editing = false) : undefined}
					/>
				{/key}
			{/if}
		</div>
	</section>

	{#if sleep.nights.length}
		<section>
			<h2>Ore di sonno</h2>
			<SleepChart nights={sleep.nights} minMinutes={sleep.min_minutes} />
		</section>
	{/if}

	<section>
		<div class="row">
			<h2>Minimo a notte, {formatDuration(sleep.min_minutes)}</h2>
			{#if !editingMinimum}
				{const current = $derived(sleep.min_minutes)}
				<button class="quiet" aria-label="Modifica il minimo" onclick={() => editMinimum(current)}>
					Modifica
				</button>
			{/if}
		</div>
		{#if editingMinimum}
			<form onsubmit={submitMinimum}>
				<label>
					Ore
					<input type="text" inputmode="numeric" autocomplete="off" required bind:value={hours} />
				</label>
				<label>
					Minuti
					<input type="text" inputmode="numeric" autocomplete="off" bind:value={minutes} />
				</label>
				<div class="buttons">
					<button class="primary">Salva minimo</button>
					<button type="button" class="quiet" onclick={() => (editingMinimum = false)}>
						Annulla
					</button>
				</div>
			</form>
			{#if minimumError}<p class="danger" role="alert">{minimumError}</p>{/if}
		{/if}
		<p class="prose">Per gli adulti si consigliano almeno 7 ore.</p>
	</section>

	{#if sleep.nights.length}
		<section>
			<LinkRow href="/sleep/nights" name="Tutte le notti" value={String(sleep.nights.length)} />
		</section>
	{/if}
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}

<style>
	h1 + section {
		padding-top: 0;
		border-top: 0;
	}

	.top {
		display: grid;
		gap: 1.5rem;
	}

	/* Hours and minutes are longer than other figures, and must fit on one line of a phone. */
	.figure {
		margin-bottom: 0.5rem;
		font-size: 2.75rem;
	}

	.prose {
		margin-bottom: 0;
	}

	.row h2 {
		margin: 0;
	}

	/* The date is nearly always today, so it reads as text until it is tapped. */
	.date {
		display: flex;
		align-items: center;
		gap: 0.375rem;
	}

	.date input {
		width: auto;
		height: 2.75rem;
		margin: 0;
		padding: 0;
		border: 0;
		background: none;
		text-decoration: underline;
		text-decoration-color: var(--control);
		text-underline-offset: 0.2em;
	}

	form {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 1rem 0.75rem;
		max-width: 28rem;
		margin-block: 0.75rem 1.25rem;
	}

	.buttons {
		display: flex;
		grid-column: 1 / -1;
		gap: 1.5rem;
	}

	@media (min-width: 56rem) {
		.top {
			grid-template-columns: minmax(0, 7fr) minmax(0, 5fr);
			align-items: end;
			gap: 5rem;
		}
	}
</style>
