<script lang="ts">
	import { addExtra, errorMessage } from '#lib/api.ts';
	import { parseNumber } from '#lib/format.ts';

	let { day, onsaved }: { day: string; onsaved: () => Promise<void> } = $props();

	let name = $state('');
	let text = $state('');
	let saving = $state(false);
	let error = $state('');

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		error = '';
		const kcal = parseNumber(text);
		if (kcal === null) {
			error = 'Enter the calories as a number, such as 250.';
			return;
		}
		saving = true;
		try {
			await addExtra(day, name, Math.round(kcal));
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
		Calories (kcal)
		<input type="text" inputmode="numeric" autocomplete="off" required bind:value={text} />
	</label>
	<label>
		What (optional)
		<input type="text" autocomplete="off" maxlength="100" bind:value={name} />
	</label>
	<button class="primary" disabled={saving}>Add</button>
</form>
{#if error}<p class="danger" role="alert">{error}</p>{/if}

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
