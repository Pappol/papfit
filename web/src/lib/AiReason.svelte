<script lang="ts">
	import type { PlanOrigin } from '#lib/api.ts';

	let {
		plan,
		busy,
		onundo,
		onstandard
	}: {
		plan: PlanOrigin;
		busy: boolean;
		onundo: () => void;
		onstandard: () => void;
	} = $props();
</script>

<div>
	<h2>Ultima revisione</h2>
	<p class="prose">{plan.reason}</p>
	{#if plan.can_undo}
		<button class="quiet" disabled={busy} onclick={onundo}>Torna al piano precedente</button>
	{/if}
	<button class="quiet" disabled={busy} onclick={onstandard}>Usa il piano standard</button>
</div>

<style>
	div {
		margin-block: 1.75rem 0.75rem;
	}

	h2 {
		margin-bottom: 0.25rem;
	}

	p {
		margin-bottom: 0.25rem;
		white-space: pre-line;
	}

	button {
		margin-right: 1.25rem;
	}
</style>
