<script lang="ts">
	import type { Snippet } from 'svelte';
	import Icon from '#lib/Icon.svelte';

	let {
		title,
		subtitle,
		previousLabel,
		nextLabel,
		onprevious,
		onnext
	}: {
		title: string;
		subtitle: string | Snippet;
		previousLabel: string;
		nextLabel: string;
		onprevious: () => void;
		/** Missing on the latest day or week. */
		onnext?: () => void;
	} = $props();
</script>

<header>
	<div>
		<h1>{title}</h1>
		<p class="muted">
			{#if typeof subtitle === 'string'}{subtitle}{:else}{@render subtitle()}{/if}
		</p>
	</div>
	<button aria-label={previousLabel} onclick={onprevious}><Icon name="left" /></button>
	<button aria-label={nextLabel} disabled={!onnext} onclick={onnext}><Icon name="right" /></button>
</header>

<style>
	header {
		display: flex;
		align-items: start;
		margin-bottom: 1.75rem;
	}

	div {
		flex: 1;
	}

	h1 {
		margin: 0;
	}

	p {
		margin: 0.125rem 0 0;
	}

	button {
		display: grid;
		place-items: center;
		width: 2.75rem;
		padding: 0;
	}

	button:last-child {
		margin-right: -0.625rem;
	}
</style>
