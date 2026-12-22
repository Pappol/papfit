<script lang="ts">
	import { ApiError, saveWeighIn, type WeighIn } from '#lib/api.ts';
	import { formatDate, parseNumber, today } from '#lib/format.ts';

	let { weighIns, onsaved }: { weighIns: WeighIn[]; onsaved: () => Promise<void> } = $props();

	let day = $state(today());
	let text = $state('');
	let saving = $state(false);
	let error = $state('');
	let saved = $state('');

	const existing = $derived(weighIns.find((w) => w.day === day));

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		error = saved = '';
		const kg = parseNumber(text);
		if (kg === null) {
			error = 'Enter your weight as a number, such as 80.5.';
			return;
		}
		saving = true;
		try {
			await saveWeighIn(day, kg);
			saved = `Saved for ${formatDate(day)}.`;
			text = '';
			await onsaved();
		} catch (problem) {
			error = problem instanceof ApiError ? problem.message : 'Something went wrong.';
		} finally {
			saving = false;
		}
	}
</script>

<form onsubmit={submit}>
	<label>
		Weight (kg)
		<input
			type="text"
			inputmode="decimal"
			autocomplete="off"
			required
			placeholder={existing ? String(existing.kg) : ''}
			bind:value={text}
		/>
	</label>
	<label>
		Date
		<input type="date" required max={today()} bind:value={day} />
	</label>
	<button class="primary" disabled={saving}>{existing ? 'Replace' : 'Save'}</button>
</form>
{#if error}
	<p class="danger" role="alert">{error}</p>
{:else if saved}
	<p class="muted" role="status">{saved}</p>
{:else if existing}
	<p class="muted">You already entered {existing.kg} kg for this day.</p>
{/if}

<style>
	form {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.75rem;
	}

	button {
		grid-column: 1 / -1;
	}

	p {
		margin: 0.75rem 0 0;
	}
</style>
