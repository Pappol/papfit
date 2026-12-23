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
	<legend class="unseen">Aspetto</legend>
	{#each THEMES as [value, name] (value)}
		<label class="tile">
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
</style>
