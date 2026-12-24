<script lang="ts">
	import { saveBody, type Body } from '#lib/api.ts';
	import { Form } from '#lib/form.svelte.ts';
	import { ACTIVITY_NAMES, parseWholeNumber, SEX_NAMES } from '#lib/format.ts';

	let {
		body,
		onsaved,
		oncancel
	}: { body: Body | null; onsaved: () => Promise<void>; oncancel?: () => void } = $props();

	// The form starts from the saved details, and then belongs to the user.
	// svelte-ignore state_referenced_locally
	let sex = $state<Body['sex'] | ''>(body?.sex ?? '');
	// svelte-ignore state_referenced_locally
	let birthYear = $state(body ? String(body.birth_year) : '');
	// svelte-ignore state_referenced_locally
	let activity = $state<Body['activity']>(body?.activity ?? 'low');

	const form = new Form(() => {
		const birth_year = parseWholeNumber(birthYear);
		if (!sex || birth_year === null || birth_year > 9999) {
			return 'Inserisci il tuo anno di nascita, per esempio 1980.';
		}
		const body = { sex, birth_year, activity };
		return async () => {
			await saveBody(body);
			await onsaved();
		};
	});
</script>

<form onsubmit={form.submit}>
	<label>
		Sesso
		<select required bind:value={sex}>
			<option value="" disabled>Scegli</option>
			{#each Object.entries(SEX_NAMES) as [value, name] (value)}
				<option {value}>{name}</option>
			{/each}
		</select>
	</label>
	<label>
		Anno di nascita
		<input type="text" inputmode="numeric" autocomplete="off" required bind:value={birthYear} />
	</label>
	<label class="wide">
		Attività in un giorno normale
		<select bind:value={activity}>
			{#each Object.entries(ACTIVITY_NAMES) as [value, name] (value)}
				<option {value}>{name}</option>
			{/each}
		</select>
	</label>
	<div class="buttons wide">
		<button class="primary" disabled={form.saving}>Salva i dati</button>
		{#if oncancel}<button type="button" class="quiet" onclick={oncancel}>Annulla</button>{/if}
	</div>
</form>
{#if form.error}<p class="danger" role="alert">{form.error}</p>{/if}

<style>
	form {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 1rem 0.75rem;
	}

	.wide {
		grid-column: 1 / -1;
	}

	.buttons {
		display: flex;
		gap: 1.5rem;
	}

	p {
		margin: 0.75rem 0 0;
	}
</style>
