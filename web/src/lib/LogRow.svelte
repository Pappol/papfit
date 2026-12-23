<script lang="ts">
	import type { Snippet } from 'svelte';
	import Icon from '#lib/Icon.svelte';

	let {
		name,
		about,
		status,
		open,
		busy,
		doneLabel,
		skipLabel,
		ontoggle,
		onlog,
		children
	}: {
		name: string;
		about: string;
		status: 'done' | 'skipped' | null;
		open: boolean;
		busy: boolean;
		/** What the tick says, such as "Mangiato". */
		doneLabel: string;
		skipLabel: string;
		ontoggle: () => void;
		/** Missing when it is too early to log anything. */
		onlog?: (status: 'done' | 'skipped' | null) => void;
		children: Snippet;
	} = $props();

	const id = $props.id();
</script>

<div class={status}>
	<div class="head">
		<button class="name" aria-expanded={open} aria-controls={id} onclick={ontoggle}>
			<span class="title">{name}</span>
			<span class="about">{about} <Icon name="down" size={14} /></span>
		</button>
		{#if onlog}
			{#if status === 'skipped'}
				<button
					class="quiet"
					aria-label="Annulla il salto: {name}"
					aria-disabled={busy}
					onclick={() => onlog(null)}
				>
					Annulla
				</button>
			{/if}
			<button
				class="tick"
				aria-label="{doneLabel}: {name}"
				aria-pressed={status === 'done'}
				aria-disabled={busy}
				onclick={() => onlog(status === 'done' ? null : 'done')}
			>
				<span class="ring">
					{#if status === 'done'}<Icon name="check" size={20} />{/if}
				</span>
			</button>
		{/if}
	</div>
	<div class="details" {id} hidden={!open}>
		{@render children()}
		{#if onlog && status !== 'skipped'}
			<button class="quiet muted" aria-disabled={busy} onclick={() => onlog('skipped')}>
				{skipLabel}
			</button>
		{/if}
	</div>
</div>

<style>
	.head {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.name {
		flex: 1;
		min-width: 0;
		padding: 0.875rem 0;
		text-align: left;
	}

	.title {
		display: block;
		font-size: 1.0625rem;
		line-height: 1.35;
	}

	.about {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		margin-top: 0.125rem;
		color: var(--text-muted);
		font-size: 0.875rem;
		font-weight: 400;
	}

	.about :global(svg) {
		transition: transform 150ms;
	}

	[aria-expanded='true'] .about :global(svg) {
		transform: rotate(180deg);
	}

	.done .title,
	.skipped .title {
		color: var(--text-muted);
		font-weight: 400;
	}

	.skipped .title {
		text-decoration: line-through;
	}

	/* The ring lines up with the edge of the page, and the area to tap is larger. */
	.tick {
		flex: none;
		display: grid;
		place-items: center;
		width: 3rem;
		height: 3rem;
		margin-right: -0.5rem;
		padding: 0;
		border-radius: 50%;
	}

	.ring {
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

	.done .ring {
		border-color: var(--green);
		background: var(--green);
	}

	.skipped .ring {
		border-style: dashed;
	}

	/* Saving is usually instant, so only a slow answer dims the buttons. */
	button[aria-disabled='true'] {
		opacity: 0.45;
		transition: opacity 150ms 300ms;
	}

	.details {
		padding-bottom: 0.5rem;
	}

	.details > .quiet {
		margin-top: 0.5rem;
		font-size: 0.875rem;
	}

	.details:not(:has(> .quiet)) {
		padding-bottom: 1.25rem;
	}
</style>
