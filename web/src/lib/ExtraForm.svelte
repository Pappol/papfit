<script lang="ts">
	import { addExtra, newKey } from '#lib/api.ts';
	import { Form } from '#lib/form.svelte.ts';
	import { parseWholeNumber } from '#lib/format.ts';

	let { day, onsaved }: { day: string; onsaved: () => Promise<void> } = $props();

	let name = $state('');
	let text = $state('');
	/** Stays the same while the same extra is sent again. What was changed is another one. */
	let key = newKey();
	const startAgain = () => (key = newKey());

	const form = new Form(() => {
		const kcal = parseWholeNumber(text);
		if (kcal === null) return 'Inserisci le calorie come numero intero, per esempio 250.';
		return async () => {
			await addExtra(day, name, kcal, key);
			startAgain();
			name = text = '';
			await onsaved();
		};
	});
</script>

<form onsubmit={form.submit} oninput={startAgain}>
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
	<button class="primary" disabled={form.saving}>Aggiungi</button>
</form>
{#if form.error}<p class="danger" role="alert">{form.error}</p>{/if}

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
