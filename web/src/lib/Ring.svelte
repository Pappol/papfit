<script lang="ts">
	import Icon from '#lib/Icon.svelte';

	let { status }: { status: 'done' | 'skipped' | null } = $props();
</script>

<span class={status}>
	{#if status === 'done'}<Icon name="check" size={20} />{/if}
</span>

<style>
	span {
		flex: none;
		box-sizing: border-box;
		display: grid;
		place-items: center;
		width: 2rem;
		height: 2rem;
		border: 1.5px solid var(--control);
		border-radius: 50%;
		color: var(--background);
		transition: background-color 150ms;
	}

	.done {
		border-color: var(--green);
		background: var(--green);
	}

	.skipped {
		border-style: dashed;
	}
</style>
