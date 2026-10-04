import { ApiError, compact, decimal, explorerUrl, number, snapshot, time } from './explorer-core.mjs';
/** @typedef {import('./explorer-types.js').Overview} Overview */
/** @typedef {import('./explorer-types.js').Market} Market */

/** @param {string} tag @param {string} [text] @param {string} [className] */
function el(tag, text = '', className = '') {
  const node = document.createElement(tag); node.textContent = text; node.className = className; return node;
}
/** @param {string} href @param {string} text */
function link(href, text) { const node = el('a', text); node.setAttribute('href', href); return node; }
/** @param {string} label @param {string | HTMLElement} value @param {string} [note] */
function stat(label, value, note = '') {
  const node = el('article', '', 'network-stat');
  const strong = el('strong'); strong.append(value);
  node.append(el('h3', label), strong, el('p', note)); return node;
}
/** @param {number} seconds */
function duration(seconds) {
  if (!Number.isFinite(seconds) || seconds < 0) throw new ApiError(502);
  if (seconds < 3600) return `${(seconds / 60).toFixed(1)} min`;
  if (seconds < 86400) return `${(seconds / 3600).toFixed(1)} hours`;
  return `${(seconds / 86400).toFixed(1)} days`;
}
/** @param {string} title */
function panel(title) { const node = el('section', '', 'explorer-panel'); node.append(el('h2', title)); return node; }
/** @param {import('./explorer-types.js').MarketSnapshot<unknown>} value @param {'coinmarketcap'|'coinlore'|'kraken'} expected */
function marketSnapshot(value, expected) {
  if (!value || value.currency !== 'USD' || value.source !== expected || !value.data) throw new ApiError(502);
  time(value.updated_at);
}
/** @param {string} tag @param {Record<string,string>} attributes */
function svgNode(tag, attributes) {
  const node = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const [name, value] of Object.entries(attributes)) node.setAttribute(name, value);
  return node;
}
/** @param {import('./explorer-types.js').MarketSnapshot<import('./explorer-types.js').PricePoint[]>} value */
function priceChart(value) {
  marketSnapshot(value, 'kraken');
  const points = value.data;
  if (!Array.isArray(points) || points.length < 24 || points.length > 25) throw new ApiError(502);
  const prices = points.map((point, i) => {
    time(point.time); decimal(point.price_usd);
    const price = Number(point.price_usd);
    if (!Number.isFinite(price) || price <= 0 || price > 1e12 || point.time > value.updated_at
      || i > 0 && (point.time <= points[i - 1].time || point.time - points[i - 1].time > 3600)) throw new ApiError(502);
    return price;
  });
  const first = points[0].time, last = points.at(-1)?.time ?? first;
  if (last - first < 23 * 3600 || value.updated_at - last > 3600) throw new ApiError(502);
  const min = Math.min(...prices), max = Math.max(...prices), range = max - min || max * .001;
  const low = min - range * .12, high = max + range * .12;
  const coordinates = points.map((point, i) => `${(12 + (point.time - first) / (last - first) * 776).toFixed(2)},${(16 + (high - prices[i]) / (high - low) * 168).toFixed(2)}`);
  const svg = svgNode('svg', {viewBox:'0 0 800 200', preserveAspectRatio:'none', role:'img', 'aria-label':`Bitcoin BTC/USD hourly prices over the last 24 hours, from $${decimal(points[0].price_usd)} to $${decimal(points.at(-1)?.price_usd ?? '')}. Kraken.`, class:'price-chart'});
  const defs = svgNode('defs', {}), gradient = svgNode('linearGradient', {id:'btc-price-fill',x1:'0',y1:'0',x2:'0',y2:'1'});
  gradient.append(svgNode('stop', {offset:'0%', 'stop-color':'#f7931a', 'stop-opacity':'.18'}), svgNode('stop', {offset:'100%', 'stop-color':'#f7931a', 'stop-opacity':'0'}));
  defs.append(gradient); svg.append(defs);
  for (const y of [24,100,184]) svg.append(svgNode('line', {x1:'12', x2:'788', y1:String(y), y2:String(y), class:'chart-grid'}));
  svg.append(svgNode('polygon', {points:`12,200 ${coordinates.join(' ')} 788,200`, fill:'url(#btc-price-fill)'}));
  svg.append(svgNode('polyline', {points:coordinates.join(' '), fill:'none', stroke:'#f7931a', 'stroke-width':'2.5', 'vector-effect':'non-scaling-stroke', 'stroke-linecap':'round', 'stroke-linejoin':'round'}));
  const wrap = el('div', '', 'price-chart-wrap'); wrap.append(svg);
  const axis = el('div', '', 'chart-axis');
  axis.append(el('span', new Date(first * 1000).toISOString().slice(11,16) + ' UTC'), el('span', '24 hours · USD'), el('span', new Date(last * 1000).toISOString().slice(11,16) + ' UTC'));
  wrap.append(axis, el('p', `Range $${min.toLocaleString('en-US',{minimumFractionDigits:2,maximumFractionDigits:2})} – $${max.toLocaleString('en-US',{minimumFractionDigits:2,maximumFractionDigits:2})}`, 'chart-range'));
  return wrap;
}
/** @param {HTMLElement} node @param {string[]} headers @param {(string | HTMLElement)[][]} rows */
function table(node, headers, rows) {
  const grid = el('table'), head = el('thead'), tr = el('tr'), body = el('tbody');
  for (const label of headers) { const th = el('th', label); th.setAttribute('scope', 'col'); tr.append(th); }
  head.append(tr);
  for (const row of rows) {
    const tr = el('tr');
    for (const cell of row) { const td = el('td'); td.append(cell); tr.append(td); }
    body.append(tr);
  }
  grid.append(head, body); node.append(grid);
}

/** @param {HTMLElement} host @param {Overview | null} overview @param {Market | null} market */
export function renderDashboard(host, overview, market) {
  const top = el('div', '', 'dashboard-top'), price = panel('Bitcoin price'); price.classList.add('price-panel');
  price.querySelector('h2')?.append(el('span', 'BTC / USD', 'price-symbol'));
  const stats = el('div', '', 'network-stats');
  let quote = market?.quote ?? null;
  try {
    if (!quote) throw new ApiError(503);
    if (!['coinmarketcap','coinlore'].includes(quote.source)) throw new ApiError(502);
    marketSnapshot(quote, quote.source);
    const name = quote.source === 'coinmarketcap' ? 'CoinMarketCap' : 'CoinLore (fallback)';
    const data = quote.data;
    for (const value of [data.price_usd, data.market_cap_usd, data.circulating_supply, data.volume_24h_usd]) decimal(value);
    if (!Number.isFinite(data.change_24h_percent)) throw new ApiError(502);
    const heading = el('div', '', 'price-heading');
    heading.append(el('strong', '$' + decimal(data.price_usd), 'btc-price'), el('span', `${data.change_24h_percent >= 0 ? '+' : ''}${data.change_24h_percent.toFixed(2)}% · 24h`, data.change_24h_percent >= 0 ? 'price-up' : 'price-down'));
    price.append(heading);
    stats.append(stat('Circulating supply', `${decimal(data.circulating_supply, 8)} BTC`, `${compact(data.circulating_supply)} BTC · ${name}`),
      stat('Market capitalization', '$' + decimal(data.market_cap_usd), '$' + compact(data.market_cap_usd) + ' USD · ' + name),
      stat('Trading volume · 24h', '$' + decimal(data.volume_24h_usd), '$' + compact(data.volume_24h_usd) + ' USD · ' + name));
    price.append(el('p', `${name} aggregated quote · Retrieved ${time(quote.updated_at)}`, 'explorer-source'));
  } catch {
    price.append(el('p', 'Price unavailable. Use Refresh to retry.', 'market-unavailable'));
    for (const label of ['Circulating supply','Market capitalization','Trading volume · 24h']) stats.append(stat(label,'Unavailable','Market feed unavailable'));
  }
  try {
    if (!market?.chart) throw new ApiError(503);
    price.append(priceChart(market.chart), el('p', `Kraken BTC/USD · Hourly closes; current hour provisional · Retrieved ${time(market.chart.updated_at)}`, 'explorer-source'));
  } catch { price.append(el('p', '24-hour chart unavailable. Use Refresh to retry.', 'market-unavailable')); }
  const side = el('div', '', 'dashboard-side');
  if (overview) {
    const chain = snapshot(overview.chain);
    if (!Number.isFinite(chain.data.difficulty) || chain.data.difficulty <= 0) throw new ApiError(502);
    const blocks = overview.blocks.map(value => snapshot(value)).sort((a,b) => b.data.height - a.data.height);
    const latest = blocks[0]?.data, oldest = blocks.at(-1)?.data;
    const average = latest && oldest && latest.height > oldest.height && latest.time > oldest.time ? (latest.time - oldest.time) / (latest.height - oldest.height) : null;
    side.append(stat('Block height', link(explorerUrl('block',chain.data.best_block_hash),number(chain.data.height)), 'Bitcoin mainnet'),
      stat('Average block time', average === null ? 'Unavailable' : duration(average), `Observed across ${blocks.length} recent blocks · target 10 min`));
    const difficulty = chain.data.difficulty.toLocaleString('en-US', {minimumFractionDigits:2, maximumFractionDigits:2});
    stats.append(stat('Network difficulty', difficulty, `${compact(chain.data.difficulty.toFixed(2))} · ${chain.source}`));
    if (overview.adjustment) {
      const adjustment = snapshot(overview.adjustment).data;
      const estimate = adjustment.estimated_change_percent;
      stats.append(stat('Next difficulty adjustment', estimate === null ? 'Estimate unavailable' : `${estimate >= 0 ? '+' : ''}${estimate.toFixed(2)}% estimated`,
        `At block ${number(adjustment.next_height)} · ${number(adjustment.blocks_remaining)} blocks remaining${adjustment.estimated_remaining_seconds === null ? '' : ' · ≈ ' + duration(adjustment.estimated_remaining_seconds)}`));
    } else stats.append(stat('Next difficulty adjustment', 'Unavailable', 'Epoch timing could not be loaded'));
    if (overview.mempool) {
      const mempool = snapshot(overview.mempool).data;
      stats.append(stat('Pending transactions', number(mempool.transactions), `${(mempool.vbytes / 1_000_000).toFixed(2)} vMB · provider’s mempool`));
    } else stats.append(stat('Pending transactions', 'Unavailable', 'Mempool snapshot unavailable'));
    for (const target of [2,6,12]) {
      const fee = overview.fees.find(value => value.data.requested_blocks === target);
      const rate = fee ? snapshot(fee).data.sat_vb : null;
      if (rate !== null && (!Number.isFinite(rate) || rate < 0)) throw new ApiError(502);
      stats.append(stat(`Fee estimate · ${target} blocks`, rate === null ? 'Unavailable' : `${rate.toFixed(2)} sat/vB`, 'Conservative estimate · inclusion not guaranteed'));
    }
    const recent = el('div', '', 'recent-grid'), blockPanel = panel('Recent blocks'), txPanel = panel('Recent transactions');
    blockPanel.id = 'recent-blocks'; txPanel.id = 'recent-transactions';
    blockPanel.append(el('p', 'Latest 10 blocks · select a height to view details above.'));
    table(blockPanel, ['Height','Transactions','Mined (UTC)'], blocks.slice(0,10).map(value => [link(explorerUrl('block',value.data.hash), number(value.data.height)), number(value.data.transactions), time(value.data.time).slice(5,19)]));
    if (!blocks.length) blockPanel.append(el('p', 'Recent blocks unavailable. Refresh to retry.'));
    if (overview.recent_transactions) {
      const value = snapshot(overview.recent_transactions), data = value.data;
      txPanel.append(el('p', `From latest block ${number(data.height)} · first 10 transactions, including coinbase.`));
      table(txPanel, ['Transaction ID','Height'], data.txids.slice(0,10).map(id => {
        const a = link(explorerUrl('transaction',id,{block_hash:data.block_hash}), id.slice(0,18) + '…' + id.slice(-8));
        a.setAttribute('title',id); a.setAttribute('aria-label', 'Transaction ' + id); a.className = 'mono';
        return [a, link(explorerUrl('block',data.block_hash),number(data.height))];
      }));
      txPanel.append(el('p', `${value.source} · Updated ${time(value.updated_at)}`, 'explorer-source'));
    } else txPanel.append(el('p', 'Recent transactions unavailable. Refresh to retry.'));
    blockPanel.append(el('p', `${[...new Set(blocks.map(value => value.source))].join(', ')} · Updated ${time(chain.updated_at)}`, 'explorer-source'));
    recent.append(blockPanel, txPanel);
    top.append(price, side); host.replaceChildren(top, stats, recent);
    host.append(el('p', `Mainnet · ${chain.source} · Updated ${time(chain.updated_at)} · Refresh for current data`, 'explorer-source'));
    if (overview.warnings.length) host.append(el('p', 'Some network data is unavailable. Available snapshots are shown; Refresh to retry.', 'dashboard-warning'));
  } else {
    side.append(stat('Block height','Unavailable','Network snapshot unavailable'), stat('Average block time','Unavailable','Network snapshot unavailable'));
    top.append(price, side); host.replaceChildren(top, stats);
    host.append(el('p', 'Network data could not be loaded. Use Refresh to retry.', 'dashboard-warning'));
  }
}
