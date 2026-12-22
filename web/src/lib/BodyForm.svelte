<script lang="ts">
	import { errorMessage, saveBody, type Body } from '#lib/api.ts';
	import { parseNumber } from '#lib/format.ts';

	let { body, onsaved }: { body: Body | null; onsaved: () => Promise<void> } = $props();

	// The form starts from the saved details, and then belongs to the user.
	// svelte-ignore state_referenced_locally
	let sex = $state<Body['sex'] | ''>(body?.sex ?? '');
	// svelte-ignore state_referenced_locally
	let birthYear = $state(body ? String(body.birth_year) : '');
	// svelte-ignore state_referenced_locally
	let activity = $state<Body['activity']>(body?.activity ?? 'low');
	let saving = $state(false);
	let error = $state('');

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		error = '';
		const birth_year = parseNumber(birthYear);
		if (!sex || birth_year === null || !Number.isInteger(birth_year) || birth_year > 9999) {
			error = 'Enter the year you were born, such as 1980.';
			return;
		}
		saving = true;
		try {
			await saveBody({ sex, birth_year, activity });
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
		Sex
		<select required bind:value={sex}>
			<option value="" disabled>Choose</option>
			<option value="female">Female</option>
			<option value="male">Male</option>
		</select>
	</label>
	<label>
		Year of birth
		<input type="text" inputmode="numeric" autocomplete="off" required bind:value={birthYear} />
	</label>
	<label class="wide">
		Activity on a normal day
		<select bind:value={activity}>
			<option value="low">Mostly sitting</option>
			<option value="light">Some walking or light exercise</option>
			<option value="moderate">On my feet, or exercise most days</option>
		</select>
	</label>
	<button class="primary wide" disabled={saving}>Save details</button>
</form>
{#if error}<p class="danger" role="alert">{error}</p>{/if}

<style>
	form {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.75rem;
	}

	.wide {
		grid-column: 1 / -1;
	}

	p {
		margin: 0.75rem 0 0;
	}
</style>
