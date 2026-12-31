// Chrome's tab can die on an AVIF made of tiles while it is still downloading, so every AVIF has to be one picture.
// macOS tools (sips, Preview) save large images as tiles. libavif and Pillow do not.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';

const root = new URL('../static/', import.meta.url);
const images = readdirSync(root, { recursive: true }).filter((file) => file.endsWith('.avif'));
const tiled = images.filter((file) => readFileSync(new URL(file, root)).subarray(0, 8192).includes('grid'));
assert.deepEqual(tiled, [], 'these AVIF files are tiled');
console.log(`${images.length} AVIF files are safe`);
