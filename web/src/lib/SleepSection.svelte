<script lang="ts">
	import type { Night } from '#lib/api.ts';
	import { formatRest } from '#lib/format.ts';
	import SleepForm from '#lib/SleepForm.svelte';

	let { day, night, onsaved }: { day: string; night?: Night; onsaved: () => Promise<void> } =
		$props();

	let editing = $state(false);

	async function saved() {
		await onsaved();
		editing = false;
	}
</script>

<section>
	{#if editing}
		<h2>Sonno</h2>
		<SleepForm {day} {night} onsaved={saved} oncancel={() => (editing = false)} />
	{:else}
		<div class="row">
			<div>
				<h2>Sonno</h2>
				<p class="muted">{night ? formatRest(night) : 'Notte non ancora segnata'}</p>
			</div>
			<button
				class="quiet"
				aria-label={night ? 'Modifica il sonno' : 'Segna il sonno'}
				onclick={() => (editing = true)}
			>
				{night ? 'Modifica' : 'Segna'}
			</button>
		</div>
	{/if}
</section>

<style>
	.row h2,
	p {
		margin: 0;
	}
</style>
