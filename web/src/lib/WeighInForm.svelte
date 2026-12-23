<script lang="ts">
	import { errorMessage, saveWeighIn, type WeighIn } from '#lib/api.ts';
	import { formatDate, formatKg, parseNumber, today } from '#lib/format.ts';

	let { weighIns, onsaved }: { weighIns: WeighIn[]; onsaved: () => Promise<void> } = $props();

	let currentDay = $state(today());
	let day = $state(today());
	let text = $state('');
	let saving = $state(false);
	let error = $state('');
	let saved = $state('');

	const existing = $derived(weighIns.find((w) => w.day === day));

	// The app can stay open overnight, and a weight must not land on yesterday unnoticed.
	function followToday() {
		if (document.visibilityState !== 'visible') return;
		if (day === currentDay) day = today();
		currentDay = today();
	}

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		error = saved = '';
		const kg = parseNumber(text);
		if (kg === null) {
			error = 'Inserisci il peso come numero, per esempio 80,5.';
			return;
		}
		saving = true;
		try {
			await saveWeighIn(day, kg);
			saved = `Peso salvato in data ${formatDate(day)}.`;
			text = '';
			await onsaved();
		} catch (problem) {
			error = errorMessage(problem);
		} finally {
			saving = false;
		}
	}
</script>

<svelte:document onvisibilitychange={followToday} />

<div>
	<form onsubmit={submit} oninput={() => (saved = '')}>
		<label>
			Peso (kg)
			<input
				type="text"
				inputmode="decimal"
				autocomplete="off"
				required
				placeholder={existing ? formatKg(existing.kg) : ''}
				bind:value={text}
			/>
		</label>
		<button class="primary" disabled={saving}>{existing ? 'Sostituisci' : 'Salva'}</button>
		<label class="date">
			{day === currentDay ? 'Oggi,' : 'In data'}
			<input type="date" aria-label="Data" required max={currentDay} bind:value={day} />
		</label>
	</form>
	{#if error}
		<p class="danger" role="alert">{error}</p>
	{:else if saved}
		<p class="muted" role="status">{saved}</p>
	{:else if existing}
		<p class="muted">Per questo giorno hai già inserito {formatKg(existing.kg)} kg.</p>
	{/if}
</div>

<style>
	form {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: end;
		column-gap: 0.75rem;
	}

	label:not(.date) input {
		font-size: 1.25rem;
		font-weight: 500;
	}

	button {
		min-width: 6.5rem;
	}

	/* The date is nearly always today, so it reads as text until it is tapped. */
	.date {
		display: flex;
		align-items: center;
		justify-self: start;
		gap: 0.375rem;
	}

	.date input {
		width: auto;
		height: 2.75rem;
		margin: 0;
		padding: 0;
		border: 0;
		background: none;
		font-size: 1rem;
		text-decoration: underline;
		text-decoration-color: var(--control);
		text-underline-offset: 0.2em;
	}

	p {
		margin: 0;
		font-size: 0.875rem;
	}
</style>
