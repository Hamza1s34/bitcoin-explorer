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
  assert.equal(files.length, 60);
  for (const file of files) {
    const html = readFileSync(file, 'utf8');
    assert.match(html, /<html lang="en">/);
    assert.equal((html.match(/<h1\b/g) ?? []).length, 1, file);
    assert.match(html, /<main id="main">/);
    const isToolOverview = file.includes(`${join('site', 'tools')}/`) && file !== join(site, 'tools/index.html');
    const isAlias = file === join(site,'tools/btc-to-satoshi/index.html');
    assert.match(html, new RegExp(`name="robots" content="${isAlias ? 'noindex' : 'index'}, follow"`));
    if (file === join(site, 'bitcoin-explorer/index.html')) {
      assert.match(html, /<script type="module" src="\/assets\/explorer\.mjs(?:\?v=[\d-]+)?"><\/script>/);
      assert.match(html, /<label for="explorer-query">/);
      assert.match(html, /id="explorer-results" aria-busy="false" tabindex="-1"/);
      assert.doesNotMatch(html, /<iframe\b|react|main\.tsx/i);
    } else if (file === join(site,'index.html')) {
      assert.match(html, /<script type="module" src="\/assets\/explorer-search\.mjs"><\/script>/);
      assert.match(html, /<label for="explorer-query">/);
      assert.match(html, /method="get" action="\/bitcoin-explorer\/"/);
      assert.doesNotMatch(html, /Sample data|search-preview|<iframe\b/i);
    } else if (isToolOverview && !file.includes('/brain-wallet-generator/')) {
      assert.match(html, /<script type="module" src="\/assets\/tools\.mjs(?:\?v=[\d-]+)?"><\/script>/);
      assert.match(html, /<form id="tool-form"/);
      assert.match(html, /<fieldset disabled>/);
      assert.doesNotMatch(html, /<iframe\b|react|main\.tsx/i);
    } else if (isToolOverview && html.includes('id="tool-form"')) {
      assert.match(html, /<script type="module" src="\/assets\/tools\.mjs(?:\?v=[\d-]+)?"><\/script>/);
      assert.match(html, /<fieldset disabled>/);
      assert.doesNotMatch(html, /<iframe\b|react|main\.tsx/i);
    } else assert.doesNotMatch(html, /<script(?! type="application\/ld\+json")|<iframe\b|<input\b/i);
    const title = html.match(/<title>([^<]+)<\/title>/)?.[1];
    const description = html.match(/name="description" content="([^"]+)"/)?.[1];
    const canonical = html.match(/rel="canonical" href="([^"]+)"/)?.[1];
    assert.ok(title && description && canonical, file);
    assert.ok(!titles.has(title) && !descriptions.has(description), file);
    if (!isAlias) {
      assert.ok(!canonicals.has(canonical),file);
      canonicals.add(canonical);
    }
    titles.add(title); descriptions.add(description);
    const relative = file.slice(site.length).replace(/index\.html$/, '');
    assert.equal(canonical, `https://qbitcoin.live${isAlias ? '/tools/btc-satoshi-converter/' : relative}`);
    const structured = JSON.parse(html.match(/<script type="application\/ld\+json">([^<]+)<\/script>/)?.[1] ?? 'null');
    assert.equal(structured?.['@context'],'https://schema.org');
    assert.equal(structured.url,canonical);
    if (isToolOverview || file === join(site,'bitcoin-explorer/index.html')) {
      assert.equal(structured.mainEntity?.['@type'],'WebApplication',file);
      assert.equal(structured.mainEntity.url,canonical,file);
      assert.equal(structured.breadcrumb?.['@type'],'BreadcrumbList',file);
      const trail = structured.breadcrumb.itemListElement;
      assert.equal(trail.length,isToolOverview ? 3 : 2,file);
      assert.equal(trail.at(-1).item,canonical,file);
      trail.forEach((item,i)=>{
        assert.equal(item['@type'],'ListItem',file);
        assert.equal(item.position,i+1,file);
        assert.ok(item.name && item.item.startsWith('https://qbitcoin.live/'),file);
      });
      assert.match(html,/<nav class="breadcrumb(?: tool-breadcrumb)?" aria-label="Breadcrumb">/);
    }
    assert.match(html, /name="twitter:card"/);
    assert.doesNotMatch(html, /Development preview|Development tools|Status: development|In development|planned wallet|roadmap/i);
    for (const [, src] of html.matchAll(/<img[^>]+src="([^"]+)"/g)) {
      assert.ok(existsSync(join(site, src)), `${file}: ${src}`);
    }
  }
});

test('explorer and tool guidance is present in the initial HTML before the footer', () => {
  const explorer = readFileSync(join(site,'bitcoin-explorer/index.html'),'utf8').split('<main id="main">')[1].split('</main>')[0];
  assert.match(explorer,/<h1>Bitcoin Block Explorer<\/h1>/);
  assert.match(explorer,/Bitcoin transaction lookup/);
  assert.match(explorer,/Bitcoin address balance and history/);
  assert.match(explorer,/href="\/bitcoin-explorer\/\?block=0"/);
  assert.match(explorer,/href="\/tools\/bitcoin-fee-estimator\/"/);
  assert.match(explorer,/Never enter a seed phrase or private key/);
  for (const file of htmlFiles(join(site,'tools')).filter(file=>file !== join(site,'tools/index.html'))) {
    const main = readFileSync(file,'utf8').split('<main id="main">')[1].split('</main>')[0];
    assert.match(main,/<h2>About this tool<\/h2>/,file);
    assert.match(main,/<h2>How to use the [^<]+<\/h2>/,file);
    assert.match(main,/<ol><li>[^<]+<\/li>/,file);
    assert.match(main,/href="\/bitcoin-explorer\/"/,file);
  }
  for (const slug of ['bitcoin-balance-checker','bitcoin-fee-estimator','bip39-seed-phrase-generator','btc-satoshi-converter','bitcoin-halving-countdown','evm-wallet-generator']) {
    const html = readFileSync(join(site,'tools',slug,'index.html'),'utf8');
    const markdown = readFileSync(join(site,'tools',slug,'index.md'),'utf8');
    for (const [,question] of html.matchAll(/<summary>([^<]+)<\/summary>/g)) {
      assert.ok(markdown.includes(question.replaceAll('&amp;','&').replaceAll('&quot;','"')),`${slug}: ${question}`);
    }
  }
});

test('static links resolve to existing pages or documented API endpoints', () => {
  for (const file of htmlFiles(site)) {
    const html = readFileSync(file, 'utf8');
    for (const [, href] of html.matchAll(/href="([^"]+)"/g)) {
      if (href.startsWith('#')) {
        assert.ok(html.includes(`id="${href.slice(1)}"`), `${file}: ${href}`);
      } else if (['mailto:info@qbitcoin.live', 'https://status.qbitcoin.live', 'https://github.com/Hamza1s34/bitcoin-explorer'].includes(href)) {
        continue;
      } else if (href.startsWith('/api/')) {
        assert.ok(['/api/v1/health', '/api/v1/ready', '/api/v1/tools'].includes(href));
      } else {
        const url = new URL(href,'https://qbitcoin.live');
        assert.equal(url.origin,'https://qbitcoin.live');
        const path = join(site,url.pathname,url.pathname.endsWith('/') ? 'index.html' : '');
        assert.ok(existsSync(path), `${file}: ${href}`);
        if (url.hash) assert.ok(readFileSync(path,'utf8').includes(`id="${url.hash.slice(1)}"`),`${file}: ${href}`);
      }
    }
  }
});

test('React is removed and the wallet guide links to local generators without fake balances', () => {
  assert.equal(existsSync(join(root,'app')),false);
  const pkg = JSON.parse(readFileSync(join(root,'package.json'),'utf8'));
  assert.ok(!Object.keys({...pkg.dependencies,...pkg.devDependencies}).some(name => /react/i.test(name)));
  const wallet = readFileSync(join(site, 'bitcoin-wallet/index.html'), 'utf8');
  assert.match(wallet, /Do not enter a seed phrase or private key/);
  assert.match(wallet, /href="\/tools\/bitcoin-wallet-generator\/"/);
  assert.doesNotMatch(wallet, /<input\b|<textarea\b|<script type="module"|Sample data|Demo balance|<button[^>]*disabled/);
});

test('sitemap includes exactly indexable canonical pages and robots advertises it', () => {
  const sitemap = readFileSync(join(site, 'sitemap.xml'), 'utf8');
  const listed = [...sitemap.matchAll(/<loc>([^<]+)<\/loc>/g)].map(match => match[1]);
  const expected = htmlFiles(site).filter(file => readFileSync(file, 'utf8').includes('content="index, follow"'))
    .map(file => readFileSync(file, 'utf8').match(/rel="canonical" href="([^"]+)"/)[1]);
  assert.deepEqual(listed.toSorted(), expected.toSorted());
  assert.equal(new Set(listed).size, listed.length);
  assert.equal(listed.length, 59);
  assert.ok(listed.every(url => !url.includes('/app/') && !url.includes('?')));
  assert.ok(listed.includes('https://qbitcoin.live/tools/bitcoin-wallet-generator/'));
  assert.ok(!listed.includes('https://qbitcoin.live/tools/btc-to-satoshi/'));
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
  assert.equal((directory.match(/class="directory-card"/g) ?? []).length, 41);
  const brain = readFileSync(join(site, 'tools/brain-wallet-generator/index.html'), 'utf8');
  assert.match(brain, /Brain wallets are unsafe for real funds/);
});

test('homepage toolkit and every footer link to all canonical tools and public pages', () => {
  const home = readFileSync(join(site,'index.html'),'utf8');
  const toolLinks = [...home.matchAll(/class="tool-link" href="([^"]+)"/g)].map(match=>match[1]);
  const tools = htmlFiles(join(site,'tools')).filter(file=> !file.endsWith('/tools/index.html') && !file.endsWith('/btc-to-satoshi/index.html'));
  assert.equal(toolLinks.length,tools.length);
  for (const file of tools) assert.ok(toolLinks.includes(file.slice(site.length).replace(/index\.html$/,'')),file);
  const urls = htmlFiles(site).map(file=>file.slice(site.length).replace(/index\.html$/,''));
  for (const file of htmlFiles(site)) {
    const footer = readFileSync(file,'utf8').split('<footer>')[1];
    for (const url of urls.filter(url=>url!=='/')) assert.ok(footer.includes(`href="${url}"`),`${file}: ${url}`);
    assert.match(footer,/Products/); assert.match(footer,/Features/); assert.match(footer,/Legal/);
  }
});

test('EVM workflow uses the local Ethereum contract and policies use the supplied email', () => {
  const evm = readFileSync(join(site,'tools/evm-wallet-generator/index.html'),'utf8');
  assert.match(evm,/data-tool="ethereum-wallet-generator" data-execution="local"/);
  assert.match(evm,/does not sign or submit Ethereum transactions/);
  for (const path of ['privacy-policy','terms','about','contact']) {
    const html = readFileSync(join(site,path,'index.html'),'utf8');
    assert.match(html,/mailto:info@qbitcoin.live/);
  }
});
