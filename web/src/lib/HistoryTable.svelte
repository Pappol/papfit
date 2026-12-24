<script lang="ts" generics="T extends { day: string }">
	import { byMonth, formatDate, formatDay } from '#lib/format.ts';

	/** Every entry that was logged, with a way to delete it. */
	let {
		entries,
		headings,
		values,
		onremove
	}: {
		entries: T[];
		headings: [string, string];
		values: (entry: T) => [string, string];
		onremove: (day: string) => void;
	} = $props();
</script>

<div class="scroll">
	<table>
		<thead>
			<tr>
				<th>Data</th>
				{#each headings as heading (heading)}<th>{heading}</th>{/each}
				<th><span class="unseen">Elimina</span></th>
			</tr>
		</thead>
		{#each byMonth(entries) as month (month.name)}
			<tbody>
				<tr><th class="month" colspan="4" scope="rowgroup">{month.name}</th></tr>
				{#each month.entries as entry (entry.day)}
					<tr>
						<td>{formatDay(entry.day, { weekday: 'short', day: 'numeric' })}</td>
						{#each values(entry) as value, i (i)}<td>{value}</td>{/each}
						<td>
							<button
								class="quiet"
								aria-label="Elimina {formatDate(entry.day)}"
								onclick={() => onremove(entry.day)}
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

<style>
	/* Larger text can make the table wider than a phone. */
	.scroll {
		position: relative;
		overflow-x: auto;
	}

	table {
		width: 100%;
		max-width: 36rem;
		border-collapse: collapse;
		font-size: 0.9375rem;
		font-variant-numeric: tabular-nums;
	}

	th,
	td {
		padding: 0 0 0 0.5rem;
		border-bottom: 1px solid var(--border);
		text-align: right;
		white-space: nowrap;
	}

	th {
		padding-block: 0.5rem;
		color: var(--text-muted);
		font-size: 0.875rem;
		font-weight: 400;
	}

	:is(th, td):first-child {
		padding-left: 0;
		text-align: left;
	}

	.month {
		padding-top: 1.75rem;
		color: var(--text);
		font-weight: 600;
	}

	.month::first-letter {
		text-transform: uppercase;
	}

	button {
		color: var(--text-muted);
	}
</style>
