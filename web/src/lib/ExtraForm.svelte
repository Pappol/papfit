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
			error = 'Enter the calories as a whole number, such as 250.';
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
		What (optional)
		<input type="text" autocomplete="off" maxlength="100" bind:value={name} />
	</label>
	<label>
		Calories
		<input type="text" inputmode="numeric" autocomplete="off" required bind:value={text} />
	</label>
	<button class="primary" disabled={saving}>Add</button>
</form>
{#if error}<p class="danger" role="alert">{error}</p>{/if}

<style>
	form {
		display: grid;
		grid-template-columns: 1fr 5.5rem auto;
		align-items: end;
		gap: 0.75rem;
	}

	p {
		margin: 0.75rem 0 0;
	}
</style>
