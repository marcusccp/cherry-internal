// Runs after the build. Tells search engines which pages exist and which address each one has.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';

const SITE = 'https://cherry-gardendless.netlify.app';
const build = new URL('../build/', import.meta.url);
const urls = [`${SITE}/`];

for (const file of readdirSync(new URL('docs/', build)).filter((name) => name.endsWith('.html'))) {
	const path = new URL(`docs/${file}`, build);
	const html = readFileSync(path, 'utf8');
	if (/<meta name="robots" content="[^"]*noindex/.test(html)) continue;
	const url = `${SITE}/docs/${file === 'index.html' ? '' : file}`;
	urls.push(url);
	if (html.includes('rel="canonical"')) continue;
	const tags = `<link rel="canonical" href="${url}"><meta property="og:url" content="${url}"><meta property="og:image" content="${SITE}/img/share.jpg"><meta name="twitter:card" content="summary_large_image">`;
	assert(html.includes('</title>'), `${file} has no title`);
	writeFileSync(path, html.replace('</title>', `</title>${tags}`));
}

writeFileSync(
	new URL('sitemap.xml', build),
	`<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls.map((url) => `<url><loc>${url}</loc></url>`).join('\n')}\n</urlset>\n`
);
writeFileSync(new URL('robots.txt', build), `User-agent: *\nAllow: /\n\nSitemap: ${SITE}/sitemap.xml\n`);

const home = readFileSync(new URL('index.html', build), 'utf8');
for (const need of ['rel="canonical"', 'og:image', 'application/ld+json', '<h1']) assert(home.includes(need), `The home page lost ${need}`);
JSON.parse(home.match(/<script type="application\/ld\+json">(.*?)<\/script>/)[1]);
console.log(`${urls.length} pages in the sitemap`);
