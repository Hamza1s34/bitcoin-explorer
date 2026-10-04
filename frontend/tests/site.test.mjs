import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const site = join(root, 'site');

function htmlFiles(directory) {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    return entry.isDirectory() ? htmlFiles(path) : path.endsWith('.html') ? [path] : [];
  });
}

test('public pages are static, accessible and have unique metadata', () => {
  const titles = new Set();
  const descriptions = new Set();
  const canonicals = new Set();
  const files = htmlFiles(site);
  assert.equal(files.length, 8);
  for (const file of files) {
    const html = readFileSync(file, 'utf8');
    assert.match(html, /<html lang="en">/);
    assert.equal((html.match(/<h1>/g) ?? []).length, 1, file);
    assert.match(html, /<main id="main">/);
    assert.match(html, /name="robots" content="noindex, follow"/);
    assert.doesNotMatch(html, /<script\b|<iframe\b|<input\b/i);
    const title = html.match(/<title>([^<]+)<\/title>/)?.[1];
    const description = html.match(/name="description" content="([^"]+)"/)?.[1];
    const canonical = html.match(/rel="canonical" href="([^"]+)"/)?.[1];
    assert.ok(title && description && canonical, file);
    assert.ok(!titles.has(title) && !descriptions.has(description) && !canonicals.has(canonical), file);
    titles.add(title); descriptions.add(description); canonicals.add(canonical);
    const relative = file.slice(site.length).replace(/index\.html$/, '');
    assert.equal(canonical, `https://qbitcoin.live${relative}`);
  }
});

test('static links resolve to existing pages or documented API endpoints', () => {
  for (const file of htmlFiles(site)) {
    const html = readFileSync(file, 'utf8');
    for (const [, href] of html.matchAll(/href="([^"]+)"/g)) {
      if (href.startsWith('#')) {
        assert.ok(html.includes(`id="${href.slice(1)}"`), `${file}: ${href}`);
      } else if (href.startsWith('https://qbitcoin.live/')) {
        continue;
      } else if (href.startsWith('/api/')) {
        assert.ok(['/api/v1/health', '/api/v1/ready'].includes(href));
      } else {
        assert.ok(href.startsWith('/'), href);
        const base = href.startsWith('/app/') ? root : site;
        assert.ok(existsSync(join(base, href, href.endsWith('/') ? 'index.html' : '')), `${file}: ${href}`);
      }
    }
  }
});

test('app entries are noindex and wallet preview accepts no secrets', () => {
  for (const page of ['index', 'explorer/index', 'wallet/index', 'tools/index']) {
    const html = readFileSync(join(root, 'app', `${page}.html`), 'utf8');
    assert.match(html, /name="robots" content="noindex, nofollow"/);
    assert.match(html, /src="\/app\/src\/main\.tsx"/);
    assert.match(html, /<noscript>/);
  }
  const wallet = readFileSync(join(root, 'app/src/pages/Wallet.tsx'), 'utf8');
  assert.match(wallet, /Do not enter a seed phrase or private key/);
  assert.doesNotMatch(wallet, /<input\b|<textarea\b|localStorage|sessionStorage|fetch\(/);
});

