<script lang="ts">
	import { deleteNight, getSleep } from '#lib/api.ts';
	import BackLink from '#lib/BackLink.svelte';
	import { formatDate, formatDuration, SLEEP_QUALITIES } from '#lib/format.ts';
	import HistoryTable from '#lib/HistoryTable.svelte';
	import Problem from '#lib/Problem.svelte';
	import { View } from '#lib/view.svelte.ts';

	/** The newest comes first. */
	const view = new View(async () => (await getSleep()).nights.toReversed());
	const { task } = view;
	const history = $derived(view.data);

	function remove(day: string) {
		if (view.busy || !confirm(`Eliminare la notte registrata in data ${formatDate(day)}?`)) return;
		view.save(() => deleteNight(day));
	}
</script>

<svelte:head><title>Tutte le notti · Papfit</title></svelte:head>

<BackLink href="/sleep" name="Sonno" />
<h1>Tutte le notti</h1>

<Problem {task} />

{#if history?.length}
	<HistoryTable
		entries={history}
		headings={['Sonno', 'Soddisfazione']}
		values={({ minutes, quality }) => [formatDuration(minutes), SLEEP_QUALITIES[quality - 1] ?? '']}
		onremove={remove}
	/>
{:else if history}
	<p class="prose">Non ci sono ancora notti segnate.</p>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}
