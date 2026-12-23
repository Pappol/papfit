<script lang="ts">
	import type { Task } from '#lib/task.svelte.ts';

	let { task }: { task: Task } = $props();
</script>

{#if task.error}
	<div role="alert">
		<p class="danger">{task.error}</p>
		<button class="quiet" disabled={task.busy} onclick={task.retry}>Try again</button>
	</div>
{/if}

<style>
	/* Stays in view, because the tap that failed may be far down the page. */
	div {
		position: sticky;
		z-index: 1;
		top: 0;
		margin-bottom: 1.25rem;
		padding-top: calc(0.5rem + env(safe-area-inset-top));
		border-bottom: 1px solid var(--border);
		background: var(--background);
	}

	p {
		margin: 0;
	}
</style>
