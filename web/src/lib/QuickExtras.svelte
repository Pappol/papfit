<script lang="ts">
	import type { QuickExtra } from '#lib/api.ts';
	import Icon from '#lib/Icon.svelte';
	import { formatKcal, formatNumber } from '#lib/format.ts';

	let {
		extras,
		busy,
		open,
		onadd,
		ontoggle
	}: {
		extras: QuickExtra[];
		busy: boolean;
		/** Whether to show all of them. The form below opens together with the rest. */
		open: boolean;
		onadd: (extra: QuickExtra) => void;
		ontoggle: () => void;
	} = $props();

	/** Longer lists make choosing harder. */
	const FEW = 4;
</script>

<ul aria-label="Extra abituali, da aggiungere con un tocco">
	{#each open ? extras : extras.slice(0, FEW) as extra (extra.name)}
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
	<li>
		<button class="other" aria-expanded={open} onclick={ontoggle}>
			{open ? 'Chiudi' : extras.length ? 'Altro' : 'Aggiungi un extra'}
			<Icon name="down" size={14} />
		</button>
	</li>
</ul>

<style>
	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		margin: 0;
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

	.other {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		border-color: transparent;
		color: var(--text-muted);
	}

	.other :global(svg) {
		transition: transform 150ms;
	}

	[aria-expanded='true'] :global(svg) {
		transform: rotate(180deg);
	}
</style>
