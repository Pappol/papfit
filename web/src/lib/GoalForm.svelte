<script lang="ts">
	import { errorMessage, saveGoal, type Goal } from '#lib/api.ts';
	import { parseNumber } from '#lib/format.ts';

	let {
		goal,
		onsaved,
		oncancel
	}: { goal: Goal | null; onsaved: () => Promise<void>; oncancel?: () => void } = $props();

	const editable = (value: number) => String(value).replace('.', ',');

	// The form starts from the saved goal, and then belongs to the user.
	// svelte-ignore state_referenced_locally
	let height = $state(goal ? editable(goal.height_cm) : '');
	// svelte-ignore state_referenced_locally
	let target = $state(goal ? editable(goal.target_kg) : '');
	let saving = $state(false);
	let error = $state('');

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		error = '';
		const height_cm = parseNumber(height);
		const target_kg = parseNumber(target);
		if (height_cm === null || target_kg === null) {
			error = 'Inserisci entrambi i valori come numeri.';
			return;
		}
		saving = true;
		try {
			await saveGoal({ height_cm, target_kg });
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
		Peso obiettivo (kg)
		<input type="text" inputmode="decimal" autocomplete="off" required bind:value={target} />
	</label>
	<label>
		Altezza (cm)
		<input type="text" inputmode="decimal" autocomplete="off" required bind:value={height} />
	</label>
	<div class="buttons">
		<button class="primary" disabled={saving}>Salva obiettivo</button>
		{#if oncancel}<button type="button" class="quiet" onclick={oncancel}>Annulla</button>{/if}
	</div>
</form>
{#if error}<p class="danger" role="alert">{error}</p>{/if}

<style>
	form {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 1rem 0.75rem;
		max-width: 28rem;
	}

	.buttons {
		display: flex;
		grid-column: 1 / -1;
		gap: 1.5rem;
	}

	p {
		margin: 0.75rem 0 0;
	}
</style>
