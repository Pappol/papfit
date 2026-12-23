<script lang="ts">
	import { addExtra, errorMessage } from '#lib/api.ts';
	import { parseWholeNumber } from '#lib/format.ts';

	let { day, onsaved }: { day: string; onsaved: () => Promise<void> } = $props();

	let name = $state('');
	let text = $state('');
	let saving = $state(false);
	let error = $state('');

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		error = '';
		const kcal = parseWholeNumber(text);
		if (kcal === null) {
			error = 'Inserisci le calorie come numero intero, per esempio 250.';
			return;
		}
		saving = true;
		try {
			await addExtra(day, name, kcal);
			name = text = '';
			await onsaved();
		} catch (problem) {
			error = errorMessage(problem);
		} finally {
			saving = false;
		}
	}
</script>

<form onsubmit={submit}>
	<label>
		Cosa
		<input
			type="text"
			autocomplete="off"
			maxlength="100"
			placeholder="facoltativo"
			bind:value={name}
		/>
	</label>
	<label>
		Calorie
		<input type="text" inputmode="numeric" autocomplete="off" required bind:value={text} />
	</label>
	<button class="primary" disabled={saving}>Aggiungi</button>
</form>
{#if error}<p class="danger" role="alert">{error}</p>{/if}

<style>
	form {
		display: grid;
		grid-template-columns: 1fr 5.5rem auto;
		align-items: end;
		gap: 0.75rem;
		margin-top: 1rem;
	}

	p {
		margin: 0.75rem 0 0;
	}
</style>
