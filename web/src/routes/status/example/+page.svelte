<script lang="ts">
	import { getHealth, startExample, stopExample } from '#lib/api.ts';
	import BackLink from '#lib/BackLink.svelte';
	import { today } from '#lib/format.ts';
	import Problem from '#lib/Problem.svelte';
	import { source } from '#lib/source.svelte.ts';
	import { Task } from '#lib/task.svelte.ts';

	const task = new Task();
	/** Any answer of the server says which data is in use. */
	let known = $state(false);

	/** Loads the app again, because every page still holds the other data. */
	const switchTo = (change: () => Promise<void>) =>
		task.run(async () => {
			await change();
			location.assign('/');
		});

	task.run(async () => {
		await getHealth();
		known = true;
	});
</script>

<svelte:head><title>Dati di esempio · Papfit</title></svelte:head>

<BackLink href="/status" name="Impostazioni" />
<h1>Dati di esempio</h1>

<Problem {task} />

{#if !known}
	{#if !task.error}<p class="muted">Caricamento…</p>{/if}
{:else if source.isExample}
	<p>Quello che vedi è inventato. I tuoi dati sono al sicuro, a parte.</p>
	<p class="prose">
		Quando torni ai tuoi dati, l'esempio viene eliminato insieme a quello che hai segnato qui.
		Succede anche quando Papfit si riavvia, per esempio per un aggiornamento.
	</p>
	<button class="primary" disabled={task.busy} onclick={() => switchTo(stopExample)}>
		Torna ai tuoi dati
	</button>
{:else}
	<p>Prova Papfit con dodici settimane di pasti, extra, attività, peso e sonno inventati.</p>
	<p class="prose">
		Puoi modificare tutto liberamente, perché i tuoi dati restano a parte. I promemoria continuano a
		seguire i tuoi dati veri.
	</p>
	<button
		class="primary"
		disabled={task.busy}
		onclick={() => switchTo(() => startExample(today()))}
	>
		{task.busy ? 'Preparazione…' : 'Usa i dati di esempio'}
	</button>
{/if}
