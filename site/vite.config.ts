import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

// A build writes hundreds of pages. Without this, each one makes the dev server reload every open tab.
export default defineConfig({ plugins: [sveltekit()], server: { watch: { ignored: ['**/build/**'] } } });
