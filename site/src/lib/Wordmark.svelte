<script lang="ts">
	let { size = 34, color = 'var(--ink)' }: { size?: number; color?: string } = $props();
</script>

<!-- The lettering is Cherry's own wordmark, drawn as strokes so it can follow the page color. -->
<img src="/img/logo.webp" width={size} height={size} alt="" />
<svg style:margin-left="{size * 0.2}px" viewBox="0 0 82 27" width={size * 2.55} height={size * 0.84} fill="none" stroke={color} stroke-width="3.15" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
	<path d="M12.2 10.2a5.9 5.9 0 1 0 0 8.4M16.8 3.5v16.6m0-6a5.3 5.3 0 0 1 10.6 0v6M42 18.5a5.95 5.95 0 1 1 1.5-5H32" />
	<path stroke={color === 'var(--ink)' ? '#a3262d' : 'var(--cherry)'} d="M48 8.8v11.4m0-6.1q.1-5.7 5.9-5.7M58 8.8v11.4m0-6.1q.1-5.7 5.9-5.7M68 8.8v5.7a5.35 5.35 0 0 0 10.7 0M78.7 8.8v10.6c0 5.4-5.2 7.4-9.3 4.4" />
</svg>
