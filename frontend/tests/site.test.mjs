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
  assert.equal(files.length, 48);
  for (const file of files) {
    const html = readFileSync(file, 'utf8');
    assert.match(html, /<html lang="en">/);
    assert.equal((html.match(/<h1>/g) ?? []).length, 1, file);
    assert.match(html, /<main id="main">/);
    const isToolOverview = file.includes(`${join('site', 'tools')}/`) && file !== join(site, 'tools/index.html');
    assert.match(html, new RegExp(`name="robots" content="${isToolOverview ? 'noindex' : 'index'}, follow"`));
    if (file === join(site, 'bitcoin-explorer/index.html')) {
      assert.match(html, /<script type="module" src="\/assets\/explorer\.mjs"><\/script>/);
      assert.match(html, /<label for="explorer-query">/);
      assert.match(html, /Never enter a seed phrase or private key/);
      assert.doesNotMatch(html, /<iframe\b|react|main\.tsx/i);
    } else if (isToolOverview && !file.includes('/brain-wallet-generator/')) {
      assert.match(html, /<script type="module" src="\/assets\/tools\.mjs"><\/script>/);
      assert.match(html, /<form id="tool-form"/);
      assert.match(html, /<fieldset disabled>/);
      assert.doesNotMatch(html, /<iframe\b|react|main\.tsx/i);
    } else if (isToolOverview && html.includes('id="tool-form"')) {
      assert.match(html, /<script type="module" src="\/assets\/tools\.mjs"><\/script>/);
      assert.match(html, /<fieldset disabled>/);
      assert.doesNotMatch(html, /<iframe\b|react|main\.tsx/i);
    } else assert.doesNotMatch(html, /<script\b|<iframe\b|<input\b/i);
    const title = html.match(/<title>([^<]+)<\/title>/)?.[1];
    const description = html.match(/name="description" content="([^"]+)"/)?.[1];
    const canonical = html.match(/rel="canonical" href="([^"]+)"/)?.[1];
    assert.ok(title && description && canonical, file);
    assert.ok(!titles.has(title) && !descriptions.has(description) && !canonicals.has(canonical), file);
    titles.add(title); descriptions.add(description); canonicals.add(canonical);
    const relative = file.slice(site.length).replace(/index\.html$/, '');
    assert.equal(canonical, `https://qbitcoin.live${relative}`);
    for (const [, src] of html.matchAll(/<img[^>]+src="([^"]+)"/g)) {
      assert.ok(existsSync(join(site, src)), `${file}: ${src}`);
    }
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
        assert.ok(['/api/v1/health', '/api/v1/ready', '/api/v1/tools'].includes(href));
      } else {
        assert.ok(href.startsWith('/'), href);
        const base = site;
        assert.ok(existsSync(join(base, href, href.endsWith('/') ? 'index.html' : '')), `${file}: ${href}`);
      }
    }
  }
});

test('React is removed and the HTML wallet preview accepts no secrets', () => {
  assert.equal(existsSync(join(root,'app')),false);
  const pkg = JSON.parse(readFileSync(join(root,'package.json'),'utf8'));
  assert.ok(!Object.keys({...pkg.dependencies,...pkg.devDependencies}).some(name => /react/i.test(name)));
  const wallet = readFileSync(join(site, 'bitcoin-wallet/index.html'), 'utf8');
  assert.match(wallet, /Do not enter a seed phrase or private key/);
  assert.doesNotMatch(wallet, /<input\b|<textarea\b|<script\b|localStorage|sessionStorage|fetch\(/);
  assert.equal((wallet.match(/<button[^>]*disabled/g) ?? []).length,3);
});

test('sitemap includes exactly indexable canonical pages and robots advertises it', () => {
  const sitemap = readFileSync(join(site, 'sitemap.xml'), 'utf8');
  const listed = [...sitemap.matchAll(/<loc>([^<]+)<\/loc>/g)].map(match => match[1]);
  const expected = htmlFiles(site).filter(file => readFileSync(file, 'utf8').includes('content="index, follow"'))
    .map(file => readFileSync(file, 'utf8').match(/rel="canonical" href="([^"]+)"/)[1]);
  assert.deepEqual(listed.toSorted(), expected.toSorted());
  assert.equal(new Set(listed).size, listed.length);
  assert.equal(listed.length, 7);
  assert.ok(listed.every(url => !url.includes('/app/') && !url.includes('/tools/bitcoin-')));
  assert.match(readFileSync(join(site, 'robots.txt'), 'utf8'), /Sitemap: https:\/\/qbitcoin.live\/sitemap.xml/);
});

test('LLM overview has resolvable markdown summaries and truthful availability', () => {
  const llms = readFileSync(join(site, 'llms.txt'), 'utf8');
  assert.match(llms, /^# QBitcoin\n\n> /);
  assert.match(llms, /explorer supports live mainnet blocks/);
  assert.match(llms, /not supported currencies/);
  for (const [, url] of llms.matchAll(/\]\((https:\/\/qbitcoin.live\/[^)]*)\)/g)) {
    const path = join(site, new URL(url).pathname);
    assert.ok(existsSync(path), url);
    assert.match(readFileSync(path, 'utf8'), /^# /);
  }
  const directory = readFileSync(join(site, 'tools/index.html'), 'utf8');
  assert.equal((directory.match(/class="directory-card"/g) ?? []).length, 40);
  const brain = readFileSync(join(site, 'tools/brain-wallet-generator/index.html'), 'utf8');
  assert.match(brain, /Brain wallets are unsafe for real funds/);
});
