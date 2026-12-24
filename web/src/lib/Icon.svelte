<script lang="ts">
	const PATHS = {
		today: 'M12 3a9 9 0 1 0 9 9M8.5 11.5l3 3L20 6',
		plan: 'M4 6h16M4 12h16M4 18h10',
		training: 'M6 7v10M3 9.5v5M18 7v10M21 9.5v5M6 12h12',
		weight: 'M3 7l6 4 4 1 8 6',
		settings:
			'M4 8h8M18 8h2M4 16h2M12 16h8M12 8a3 3 0 1 0 6 0a3 3 0 1 0-6 0M6 16a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
		check: 'M5 12.5l4.5 4.5L19 7.5',
		plus: 'M12 5v14M5 12h14',
		left: 'M15 5l-7 7 7 7',
		right: 'M9 5l7 7-7 7',
		down: 'M5 9l7 7 7-7'
	};

	let { name, size = 24 }: { name: keyof typeof PATHS; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
	<path d={PATHS[name]} />
</svg>

<style>
	svg {
		display: block;
		flex: none;
	}

	path {
		fill: none;
		stroke: currentColor;
		stroke-width: 1.75;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
</style>
