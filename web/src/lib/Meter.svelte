<script lang="ts">
	/** How much of something is done, such as 6 of 7. The heading above says what it counts. */
	let { value, max }: { value: number; max: number } = $props();
</script>

<!-- The numbers beside it say the same in words. -->
<div aria-hidden="true"><span style:width="{Math.min(1, value / max) * 100}%"></span></div>

<style>
	div {
		height: 0.75rem;
		overflow: hidden;
		border-radius: 0.25rem;
		background: var(--subtle);
	}

	span {
		display: block;
		height: 100%;
		border-radius: 0.25rem;
		background: var(--orange);
	}
</style>
