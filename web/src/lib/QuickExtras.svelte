<script lang="ts">
	import type { QuickExtra } from '#lib/api.ts';
	import { formatKcal, formatNumber } from '#lib/format.ts';

	let {
		extras,
		busy,
		onadd
	}: { extras: QuickExtra[]; busy: boolean; onadd: (extra: QuickExtra) => void } = $props();
</script>

<ul aria-label="Extra abituali, da aggiungere con un tocco">
	{#each extras as extra (extra.name)}
		<li>
			<button
				aria-label="Aggiungi {extra.name}, {formatKcal(extra.kcal)}"
				aria-disabled={busy}
				onclick={() => onadd(extra)}
			>
				{extra.name} <span class="muted">{formatNumber(extra.kcal)}</span>
			</button>
		</li>
	{/each}
</ul>

<style>
	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		margin: 0 0 1.25rem;
		padding: 0;
		list-style: none;
	}

	li {
		max-width: 100%;
	}

	button {
		max-width: 100%;
		padding: 0.5rem 0.875rem;
		border: 1px solid var(--control);
		font-size: 0.875rem;
		font-weight: 400;
		overflow-wrap: anywhere;
	}
</style>
