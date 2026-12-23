<script lang="ts">
	const THEMES = [
		['', 'Automatico'],
		['light', 'Chiaro'],
		['dark', 'Scuro']
	] as const;

	let theme = $state(localStorage.getItem('theme') ?? '');

	function apply() {
		if (theme) localStorage.setItem('theme', theme);
		else localStorage.removeItem('theme');
		window.applyTheme();
	}
</script>

<fieldset>
	<legend class="prose">Automatico segue l'impostazione del dispositivo.</legend>
	{#each THEMES as [value, name] (value)}
		<label>
			<input type="radio" name="theme" {value} bind:group={theme} onchange={apply} />
			{name}
		</label>
	{/each}
</fieldset>

<style>
	fieldset {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 0.25rem;
		max-width: 24rem;
		margin: 0;
		padding: 0;
		border: 0;
	}

	legend {
		margin-bottom: 0.75rem;
		padding: 0;
	}

	label {
		position: relative;
		display: grid;
		place-items: center;
		min-height: 2.75rem;
		border-radius: 0.625rem;
	}

	label:has(:checked) {
		background: var(--subtle);
		box-shadow: inset 0 0 0 1.5px var(--secondary);
		color: var(--text);
		font-weight: 500;
	}

	label:has(:focus-visible) {
		outline: 2px solid var(--text);
		outline-offset: 2px;
	}

	/* The whole tile is the button, so the box itself covers it invisibly. */
	input {
		position: absolute;
		inset: 0;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}
</style>
