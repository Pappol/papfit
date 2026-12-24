<script lang="ts">
	import { deleteWeighIn, getWeight } from '#lib/api.ts';
	import BackLink from '#lib/BackLink.svelte';
	import { formatDate, formatKg } from '#lib/format.ts';
	import HistoryTable from '#lib/HistoryTable.svelte';
	import Problem from '#lib/Problem.svelte';
	import { View } from '#lib/view.svelte.ts';

	/** The newest comes first. */
	const view = new View(async () => (await getWeight()).weigh_ins.toReversed());
	const { task } = view;
	const history = $derived(view.data);

	function remove(day: string) {
		if (view.busy || !confirm(`Eliminare il peso registrato in data ${formatDate(day)}?`)) return;
		view.save(() => deleteWeighIn(day));
	}
</script>

<svelte:head><title>Tutte le pesate · Papfit</title></svelte:head>

<BackLink href="/weight" name="Peso" />
<h1>Tutte le pesate</h1>

<Problem {task} />

{#if history?.length}
	<p class="prose">
		La tendenza è il peso senza gli alti e bassi di ogni giorno, dovuti soprattutto ai liquidi.
		Guarda questa, non la singola pesata.
	</p>
	<HistoryTable
		entries={history}
		headings={['Bilancia', 'Tendenza']}
		values={({ kg, trend_kg }) => [formatKg(kg), formatKg(trend_kg)]}
		onremove={remove}
	/>
{:else if history}
	<p class="prose">Non ci sono ancora pesate.</p>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}
