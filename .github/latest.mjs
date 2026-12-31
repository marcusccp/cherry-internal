// Writes latest.json, the file Cherry Loader reads to find and check its next version.
// Run with: node .github/latest.mjs <folder with the packages and their .sig files>
import { readFileSync, writeFileSync } from 'node:fs';

const out = process.argv[2];
const { version } = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));
// A manifest that promises a version the app does not carry would make it update forever.
if (process.env.GITHUB_REF_NAME !== `v${version}`) throw new Error(`The tag ${process.env.GITHUB_REF_NAME} does not match version ${version}`);

const platforms = {};
const add = (target, file) =>
	(platforms[target] = {
		url: `https://github.com/${process.env.GITHUB_REPOSITORY}/releases/download/v${version}/${file}`,
		signature: readFileSync(`${out}/${file}.sig`, 'utf8').trim()
	});

for (const [arch, name] of [['x86_64', 'x64'], ['aarch64', 'arm64']]) {
	add(`darwin-${arch}`, 'Cherry-mac-update.tar.gz');
	add(`windows-${arch}`, `Cherry-windows-${name}-user.exe`);
	add(`windows-${arch}-system`, `Cherry-windows-${name}-system.exe`);
	add(`linux-${arch}-appimage`, `Cherry-linux-${name}.AppImage`);
	add(`linux-${arch}-deb`, `Cherry-linux-${name}.deb`);
	add(`linux-${arch}-rpm`, `Cherry-linux-${name}.rpm`);
}
writeFileSync(`${out}/latest.json`, JSON.stringify({ version, platforms }, null, 2));
