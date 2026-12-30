import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	plugins: [sveltekit()],
	clearScreen: false,
	build: {
		target: 'es2022',
		sourcemap: false,
		cssMinify: true
	},
	server: {
		port: 1420,
		strictPort: true
	}
});
