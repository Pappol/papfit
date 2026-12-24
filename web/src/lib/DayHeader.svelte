<script lang="ts">
	import BackLink from '#lib/BackLink.svelte';
	import { dayPath } from '#lib/day.svelte.ts';
	import { formatDay, formatDayName, today } from '#lib/format.ts';

	/** The top of a page that logs one thing. The link back also says which day it is about. */
	let { day, title }: { day: string; title: string } = $props();

	const name = $derived(
		day === today()
			? formatDayName(day)
			: `${formatDayName(day)}, ${formatDay(day, { day: 'numeric', month: 'long' })}`
	);
</script>

<svelte:head><title>{title}, {name} · Papfit</title></svelte:head>

<BackLink href={dayPath('/', day)} {name} />
<h1>{title}</h1>
