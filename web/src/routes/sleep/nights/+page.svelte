<script lang="ts">
	import { deleteNight, getSleep, type Night } from '#lib/api.ts';
	import BackLink from '#lib/BackLink.svelte';
	import { byMonth, formatDate, formatDay, formatDuration, SLEEP_QUALITIES } from '#lib/format.ts';
	import Problem from '#lib/Problem.svelte';
	import { Task } from '#lib/task.svelte.ts';

	/** The newest comes first. */
	let history = $state.raw<Night[]>();
	const task = new Task();

	async function refresh() {
		history = (await getSleep()).nights.toReversed();
	}

	const remove = (day: string) =>
		task.run(async () => {
			if (!confirm(`Eliminare la notte registrata in data ${formatDate(day)}?`)) return;
			await deleteNight(day);
			await refresh();
		});

	function refreshWhenVisible() {
		if (document.visibilityState === 'visible') task.refresh(refresh);
	}

	task.run(refresh);
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Tutte le notti · Papfit</title></svelte:head>

<BackLink href="/sleep" name="Sonno" />
<h1>Tutte le notti</h1>

<Problem {task} />

{#if history?.length}
	<div class="scroll">
		<table class="history">
			<thead>
				<tr>
					<th>Data</th><th>Sonno</th><th>Soddisfazione</th><th>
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
							<td>{formatDuration(entry.minutes)}</td>
							<td>{SLEEP_QUALITIES[entry.quality - 1]}</td>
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
	<p class="prose">Non ci sono ancora notti segnate.</p>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}
