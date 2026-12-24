<script lang="ts">
	import { deleteWeighIn, getWeight, type WeighIn } from '#lib/api.ts';
	import BackLink from '#lib/BackLink.svelte';
	import { byMonth, formatDate, formatDay, formatKg } from '#lib/format.ts';
	import Problem from '#lib/Problem.svelte';
	import { Task } from '#lib/task.svelte.ts';

	/** The newest comes first. */
	let history = $state.raw<WeighIn[]>();
	const task = new Task();

	async function refresh() {
		history = (await getWeight()).weigh_ins.toReversed();
	}

	const remove = (day: string) =>
		task.run(async () => {
			if (!confirm(`Eliminare il peso registrato in data ${formatDate(day)}?`)) return;
			await deleteWeighIn(day);
			await refresh();
		});

	function refreshWhenVisible() {
		if (document.visibilityState === 'visible') task.refresh(refresh);
	}

	task.run(refresh);
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Tutte le pesate · Papfit</title></svelte:head>

<BackLink href="/weight" name="Peso" />
<h1>Tutte le pesate</h1>

<Problem {task} />

{#if history?.length}
	<p class="prose">
		La tendenza è il peso senza gli alti e bassi di ogni giorno, dovuti soprattutto ai liquidi.
		Guarda questa, non la singola pesata.
	</p>
	<div class="scroll">
		<table class="history">
			<thead>
				<tr>
					<th>Data</th><th>Bilancia</th><th>Tendenza</th><th>
						<span class="unseen">Elimina</span>
					</th>
				</tr>
			</thead>
			{#each byMonth(history) as month (month.name)}
				<tbody>
					<tr><th class="month" colspan="4" scope="rowgroup">{month.name}</th></tr>
					{#each month.entries as entry (entry.day)}
						<tr>
							<td>{formatDay(entry.day, { weekday: 'short', day: 'numeric' })}</td>
							<td>{formatKg(entry.kg)}</td>
							<td>{formatKg(entry.trend_kg)}</td>
							<td>
								<button
									class="quiet"
									aria-label="Elimina {formatDate(entry.day)}"
									onclick={() => remove(entry.day)}
								>
									Elimina
								</button>
							</td>
						</tr>
					{/each}
				</tbody>
			{/each}
		</table>
	</div>
{:else if history}
	<p class="prose">Non ci sono ancora pesate.</p>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}
