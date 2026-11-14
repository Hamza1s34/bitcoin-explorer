import { api, ApiError, btc, decimal, explorerUrl, number, snapshot, time } from './explorer-core.mjs';

/** @typedef {import('./explorer-types.js').AddressHistory['transactions'][number]} HistoryItem */
/** @typedef {import('./explorer-types.js').TransactionFlow} TransactionFlow */

/** Current USD estimate, rounded to cents with exact decimal arithmetic.
 * @param {string} satoshis @param {string} price */
export function usd(satoshis, price) {
  btc(satoshis); decimal(price);
  const [whole, fraction = ''] = price.split('.');
  const scale = 100_000_000n * 10n ** BigInt(fraction.length);
  const sat = BigInt(satoshis);
  const cents = ((sat < 0n ? -sat : sat) * BigInt(whole + fraction) * 100n + scale / 2n) / scale;
  return `${sat < 0n ? '-' : ''}$${(cents / 100n).toLocaleString('en-US')}.${(cents % 100n).toString().padStart(2, '0')}`;
}

/** Preserve provider cursors when displaying fewer than 25 rows.
 * @param {import('./explorer-types.js').AddressHistory} history */
export function addressHistoryPage(history) {
  if (!Array.isArray(history.transactions) || history.transactions.length > 25) throw new ApiError(502);
  const transactions = history.transactions.slice(0, 15);
  const next = history.transactions.length > 15 ? transactions[14].txid : history.next_cursor;
  if (next !== null && !/^[a-f\d]{64}$/i.test(next)) throw new ApiError(502);
  return {transactions, next};
}
/** @param {string} tag @param {string} [text] @param {string} [className] */
function element(tag, text = '', className = '') {
  const node = document.createElement(tag); node.textContent = text; node.className = className; return node;
}
/** @param {string} path @param {string} [className] */
function icon(path, className = 'icon') {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('viewBox', '0 0 24 24'); svg.setAttribute('class', className); svg.setAttribute('aria-hidden', 'true');
  const shape = document.createElementNS(svg.namespaceURI, 'path'); shape.setAttribute('d', path); svg.append(shape); return svg;
}
/** @param {string} href @param {string} text */
function link(href, text) {
  const node = document.createElement('a'); node.href = href; node.textContent = text; return node;
}
/** @param {string} label @param {string} path */
function iconButton(label, path) {
  const button = document.createElement('button'); button.type = 'button'; button.className = 'address-action';
  button.setAttribute('aria-label', label); button.title = label; button.append(icon(path)); return button;
}
/** @param {string} title @param {string} className */
function panel(title, className) {
  const node = element('section', '', `explorer-panel ${className}`); node.append(element('h2', title)); return node;
}
/** @param {string} address */
function avatar(address) {
  const node = element('div', '', 'address-avatar');
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('viewBox', '0 0 5 5'); svg.setAttribute('aria-hidden', 'true');
  let path = '';
  for (let y = 0; y < 5; y++) for (let x = 0; x < 3; x++) {
    if (!(address.charCodeAt((y * 3 + x) % address.length) & (1 << (y % 5)))) continue;
    path += `M${x} ${y}h1v1h-1z`;
    if (x < 2) path += `M${4 - x} ${y}h1v1h-1z`;
  }
  const shape = document.createElementNS(svg.namespaceURI, 'path'); shape.setAttribute('d', path); svg.append(shape); node.append(svg); return node;
}
/** @param {HTMLElement} node @param {string} label @param {string} value */
function metric(node, label, value) {
  const cell = element('div'); cell.append(element('dt', label), element('dd', value)); node.append(cell);
}

/** @param {number | null} value */
function riskScore(value) {
  if (value === null) return 'Not scored';
  if (typeof value !== 'number' || !Number.isFinite(value) || value < 0 || value > 100) throw new ApiError(502);
  return value.toLocaleString('en-US', {maximumFractionDigits: 2});
}
/** @param {HTMLElement} parent @param {import('./explorer-types.js').AmlReport} report @param {string} address */
function amlReport(parent, report, address) {
  if (report.address !== address || report.network !== 'mainnet' || report.source !== 'publicaml'
    || typeof report.found !== 'boolean' || !Array.isArray(report.attributions) || report.attributions.length > 7
    || !Array.isArray(report.fund_sources) || report.fund_sources.length > 5
    || !Array.isArray(report.risk_sources) || report.risk_sources.length > 10
    || !Array.isArray(report.counterparties) || report.counterparties.length > 5) throw new ApiError(502);
  const score = report.found ? riskScore(report.score) : 'No data';
  if (!report.found && (report.score !== null || report.level !== null)
    || report.score !== null && !['LOW', 'MEDIUM', 'HIGH', 'CRITICAL'].includes(report.level ?? '')) throw new ApiError(502);
  const heading = element('div', '', 'aml-heading'); heading.append(element('h3', 'AML assessment'));
  if (report.score !== null) heading.append(element('span', `${report.level} risk`, `aml-risk aml-risk-${report.level?.toLowerCase()}`));
  const main = element('div', '', 'aml-score'); main.append(element('strong', score), element('span', report.score === null ? 'PublicAML coverage' : '/ 100 · Risk score'));
  parent.append(heading, main);
  if (!report.found) parent.append(element('p', 'PublicAML has no data for this address. Its risk has not been assessed.'));
  else {
    const stats = element('dl', '', 'address-stats aml-stats');
    metric(stats, 'Entity', report.label ?? 'Not attributed'); metric(stats, 'Direct exposure', riskScore(report.direct_exposure));
    metric(stats, 'Indirect exposure', riskScore(report.indirect_exposure)); metric(stats, 'Source-of-funds risk', report.source_of_funds_risk ?? 'Unavailable');
    for (const item of report.attributions) metric(stats, item.axis.replaceAll('_', ' '), item.category);
    parent.append(stats);
    if (report.source_of_funds_complete === false) parent.append(element('p', 'Source-of-funds coverage is partial.', 'aml-note'));
    for (const [title, lines] of /** @type {[string, string[]][]} */ ([
      ['Top funding sources', report.fund_sources.map(item => `${item.label ?? item.category ?? 'Unattributed'} · ${riskScore(item.percentage)}%`)],
      ['Risk signals', report.risk_sources.map(item => `${item.category ?? 'Unclassified'} · ${riskScore(item.score)}/100 · ${number(item.hops)} hops · ${item.source ?? 'Source unavailable'}`)]
    ])) {
      if (!lines.length) continue;
      const block = element('div', '', 'aml-breakdown'); block.append(element('h4', title));
      const list = element('ul'); for (const line of lines) list.append(element('li', line)); block.append(list); parent.append(block);
    }
    if (report.counterparties.length) {
      const block = element('div', '', 'aml-breakdown'); block.append(element('h4', 'Top counterparties'));
      const list = element('ul');
      for (const party of report.counterparties) {
        const item = element('li');
        const lookup = link(explorerUrl(/^[a-f\d]{64}$/i.test(party.id) ? 'transaction' : 'address', party.id), party.id); lookup.className = 'mono';
        item.append(lookup, element('span', `${party.label ?? party.category ?? 'Unattributed'} · ${number(party.transactions)} transactions`)); list.append(item);
      }
      block.append(list); parent.append(block);
    }
  }
  parent.append(element('p', `PublicAML · Checked ${time(report.updated_at)}`, 'explorer-source'));
  parent.append(element('p', 'This third-party assessment can be incomplete and does not guarantee that an address is safe.', 'aml-note'));
}
/** @param {string} address @param {AbortSignal} signal */
function amlCheck(address, signal) {
  const button = document.createElement('button'); button.type = 'button'; button.className = 'button secondary aml-check';
  const label = document.createTextNode('Check AML');
  button.append(icon('M12 3 3 7v5c0 5 9 9 9 9s9-4 9-9V7zM8 12l3 3 5-6'), label);
  const result = element('div', '', 'aml-results'); result.hidden = true; result.setAttribute('aria-live', 'polite');
  result.id = 'address-aml-result'; button.setAttribute('aria-controls', result.id);
  button.setAttribute('aria-expanded', 'false');
  const note = element('p', 'On click, this public address is sent to PublicAML for screening.', 'aml-privacy');
  button.addEventListener('click', async () => {
    if (button.disabled) return;
    button.disabled = true; label.textContent = 'Checking AML…'; button.setAttribute('aria-expanded', 'true');
    result.hidden = false; result.setAttribute('aria-busy', 'true'); result.replaceChildren();
    const loading = element('div', '', 'aml-loading address-skeleton'); loading.setAttribute('aria-hidden', 'true');
    loading.append(placeholder('skeleton-name'), placeholder('skeleton-balance'));
    const stats = element('dl', '', 'address-stats aml-stats');
    for (let i = 0; i < 4; i++) { const stat = element('div'); stat.append(placeholder('skeleton-type'), placeholder('skeleton-stat')); stats.append(stat); }
    loading.append(stats); result.append(loading);
    try {
      const response = await fetch(`/api/v1/explorer/addresses/${encodeURIComponent(address)}/aml`, {method: 'POST',
        signal: AbortSignal.any([signal, AbortSignal.timeout(30_000)]), cache: 'no-store', credentials: 'omit', referrerPolicy: 'no-referrer'});
      if (!response.ok) throw new ApiError(response.status);
      const report = await response.json();
      if (signal.aborted) return;
      const rendered = element('div'); amlReport(rendered, report, address); result.replaceChildren(...rendered.children);
    } catch (error) {
      if (!signal.aborted) result.replaceChildren(element('p', error instanceof ApiError && error.status === 404
        ? 'AML checking requires the updated Rust API on this server.'
        : error instanceof ApiError && error.status === 429 ? 'Too many AML checks. Wait a minute and try again.' : 'AML checking is temporarily unavailable. Please try again.'));
    } finally {
      result.setAttribute('aria-busy', 'false'); button.disabled = false; label.textContent = 'Check AML';
    }
  });
  return {button, result, note};
}

/** @param {HTMLElement} node @param {string} address @param {AbortSignal} signal */
function qrCode(node, address, signal) {
  const button = iconButton('Show address QR code', 'M3 3h6v6H3zM15 3h6v6h-6zM3 15h6v6H3zM15 15h2v2h-2zM19 15h2v6h-6v-2');
  const dialog = document.createElement('dialog'); dialog.className = 'address-qr-dialog';
  dialog.setAttribute('aria-label', 'Bitcoin address QR code');
  const heading = element('div', '', 'address-qr-heading');
  const close = iconButton('Close QR code', 'm6 6 12 12M6 18 18 6');
  heading.append(element('h2', 'Address QR code'), close);
  const preview = element('div', '', 'address-qr-preview');
  const status = element('p'); status.setAttribute('role', 'status');
  dialog.append(heading, preview, element('code', address), status);
  node.append(button, dialog);
  /** @type {Worker | undefined} */ let worker;
  let complete = false;
  const stop = () => { worker?.terminate(); worker = undefined; };
  close.addEventListener('click', () => dialog.close());
  dialog.addEventListener('close', stop);
  signal.addEventListener('abort', () => { stop(); dialog.close(); }, {once: true});
  button.addEventListener('click', () => {
    dialog.showModal();
    if (complete || worker) return;
    status.textContent = 'Generating QR code…';
    preview.replaceChildren(element('div', '', 'address-qr-skeleton skeleton-bar'));
    worker = new Worker(new URL('./tool-worker.mjs?v=20261113-7', import.meta.url), {type: 'module'});
    const timer = setTimeout(() => { stop(); status.textContent = 'QR code could not load. Close and reopen to retry.'; preview.replaceChildren(); }, 30_000);
    worker.onmessage = ({data}) => {
      clearTimeout(timer); stop(); preview.replaceChildren();
      const rows = data.result?.rows;
      if (data.error || !Array.isArray(rows) || rows.length < 21 || rows.length > 177
        || !rows.every(row => typeof row === 'string' && row.length === rows.length && /^[01]+$/.test(row))) {
        status.textContent = 'QR code could not load. Close and reopen to retry.'; return;
      }
      const canvas = document.createElement('canvas');
      const scale = 6, quiet = 4;
      canvas.width = canvas.height = (rows.length + quiet * 2) * scale;
      canvas.className = 'payment-qr'; canvas.setAttribute('role', 'img'); canvas.setAttribute('aria-label', `Bitcoin QR code for ${address}`);
      const context = canvas.getContext('2d');
      if (!context) { status.textContent = 'QR code rendering is unavailable.'; return; }
      context.fillStyle = '#fff'; context.fillRect(0, 0, canvas.width, canvas.height); context.fillStyle = '#000';
      rows.forEach((row, y) => [...row].forEach((bit, x) => { if (bit === '1') context.fillRect((x + quiet) * scale, (y + quiet) * scale, scale, scale); }));
      preview.append(canvas); status.textContent = ''; complete = true;
    };
    worker.onerror = () => { clearTimeout(timer); stop(); preview.replaceChildren(); status.textContent = 'QR code could not load. Close and reopen to retry.'; };
    worker.postMessage({tool: 'bitcoin-qr-code-generator', execution: 'local', input: {address, network: 'mainnet'}});
    dialog.addEventListener('close', () => clearTimeout(timer), {once: true});
  });
}

/** @param {import('./explorer-types.js').Snapshot<import('./explorer-types.js').Address>} value
 * @param {HTMLElement} output @param {AbortSignal} signal */
export function renderAddress(value, output, signal) {
  const data = snapshot(value).data;
  const node = panel('Public address', 'address-profile'); node.querySelector('h2')?.classList.add('sr-only');
  const identity = element('div', '', 'address-identity');
  const aml = amlCheck(data.address, signal);
  const name = element('div', '', 'address-identity-text');
  name.append(element('h2', `${data.address.slice(0, 8)}…${data.address.slice(-8)}`, 'address-name mono'));
  const types = {p2pkh: 'Legacy · P2PKH', p2sh: 'Script hash · P2SH', p2wpkh: 'Native SegWit · P2WPKH', p2wsh: 'Native SegWit · P2WSH', p2tr: 'Taproot · P2TR'};
  name.append(element('p', `${types[/** @type {keyof typeof types} */ (data.address_type)] ?? data.address_type} · Bitcoin mainnet`, 'address-type'));
  identity.append(avatar(data.address), name, aml.button); node.append(identity);
  const addressLine = element('div', '', 'address-full');
  addressLine.append(element('code', data.address));
  const actions = element('div', '', 'address-actions');
  const copy = iconButton('Copy address', 'M9 9h12v12H9zM15 9V3H3v12h6'); copy.classList.add('address-copy');
  const copyStatus = element('span', '', 'sr-only'); copyStatus.setAttribute('role', 'status');
  copy.addEventListener('click', async () => {
    try { await navigator.clipboard.writeText(data.address); copyStatus.textContent = 'Address copied.'; copy.title = 'Copied'; }
    catch { copyStatus.textContent = 'Copy unavailable. Select and copy the address.'; copy.title = 'Select and copy the address'; }
  });
  actions.append(copy, copyStatus); qrCode(actions, data.address, signal); addressLine.append(actions); node.append(addressLine);
  const balance = element('div', '', 'address-balance');
  balance.append(element('p', 'Confirmed balance', 'address-balance-label'));
  const amount = element('div', '', 'address-balance-amount');
  const dollar = element('span', '(USD price loading…)', 'address-usd');
  amount.append(element('strong', btc(data.confirmed_balance_sat)), dollar); balance.append(amount, aml.note, aml.result); node.append(balance);
  node.append(element('p', 'One public address. A wallet may contain many addresses.', 'address-footnote'));
  const summary = panel('Summary', 'address-summary');
  const stats = element('dl', '', 'address-stats');
  metric(stats, 'Total received', btc(data.total_received_sat)); metric(stats, 'Total sent', btc(data.total_sent_sat));
  metric(stats, 'Total volume · received + sent', btc((BigInt(data.total_received_sat) + BigInt(data.total_sent_sat)).toString()));
  metric(stats, 'Total transactions', number(data.confirmed_transactions + data.unconfirmed_transactions));
  metric(stats, 'Confirmed transactions', number(data.confirmed_transactions)); metric(stats, 'Pending transactions', number(data.unconfirmed_transactions));
  metric(stats, 'Pending balance change', btc(data.unconfirmed_delta_sat, true)); metric(stats, 'Unspent outputs', number(data.confirmed_utxos));
  summary.append(stats, element('p', `Mainnet · Blockstream Esplora · Updated ${time(value.updated_at)}`, 'explorer-source'));
  output.append(node, summary);
  // A failed quote must not hide the balance or history; there is no background polling.
  void api('market', AbortSignal.any([signal, AbortSignal.timeout(30_000)])).then(/** @param {import('./explorer-types.js').Market} market */ market => {
    const quote = market.quote;
    if (!quote || quote.currency !== 'USD' || !['coinmarketcap', 'coinlore'].includes(quote.source)) throw new ApiError(502);
    decimal(quote.data.price_usd);
    dollar.textContent = `(${usd(data.confirmed_balance_sat, quote.data.price_usd)} USD)`;
    dollar.title = `Current BTC price: $${decimal(quote.data.price_usd)} · ${quote.source === 'coinmarketcap' ? 'CoinMarketCap' : 'CoinLore'} · ${time(quote.updated_at)}`;
  }).catch(() => { if (!signal.aborted) dollar.textContent = '(USD value unavailable)'; });
}

/** @param {string} className */
function placeholder(className = '') { return element('span', '', `skeleton-bar ${className}`); }
/** @param {HTMLElement} output @param {boolean} [profile] */
export function addressSkeleton(output, profile = true) {
  /** @type {HTMLElement[]} */ const nodes = [];
  if (profile) {
    const identity = panel('Loading address', 'address-profile skeleton-panel address-skeleton');
    identity.setAttribute('aria-hidden', 'true'); identity.querySelector('h2')?.remove();
    const head = element('div', '', 'address-identity');
    const name = element('div', '', 'address-identity-text'); name.append(placeholder('skeleton-name'), placeholder('skeleton-type'));
    head.append(placeholder('address-avatar'), name, placeholder('skeleton-aml-button')); identity.append(head);
    const address = element('div', '', 'address-full'); address.append(placeholder('skeleton-address'));
    const actions = element('div', '', 'address-actions'); actions.append(placeholder('address-action'), placeholder('address-action')); address.append(actions); identity.append(address);
    const balance = element('div', '', 'address-balance');
    const amount = element('div', '', 'address-balance-amount'); amount.append(placeholder('skeleton-balance'));
    balance.append(placeholder('skeleton-type'), amount, placeholder('skeleton-type')); identity.append(balance, placeholder('skeleton-type'));
    const summary = panel('Summary', 'address-summary skeleton-panel address-skeleton'); summary.setAttribute('aria-hidden', 'true');
    const stats = element('dl', '', 'address-stats');
    for (let i = 0; i < 8; i++) { const stat = element('div'); stat.append(placeholder('skeleton-type'), placeholder('skeleton-stat')); stats.append(stat); }
    summary.append(stats); nodes.push(identity, summary);
  }
  const history = panel('Transactions', 'address-history skeleton-panel address-skeleton'); history.setAttribute('aria-hidden', 'true');
  history.append(placeholder('skeleton-type'));
  const list = element('div', '', 'address-transaction-list');
  for (let i = 0; i < 15; i++) {
    const row = element('div', '', 'address-transaction-head');
    const text = element('div', '', 'address-transaction-info'); text.append(placeholder('skeleton-type'), placeholder('skeleton-txid'));
    row.append(placeholder('skeleton-chevron'), placeholder('transaction-direction'), text, placeholder('skeleton-value')); list.append(row);
  }
  history.append(list); nodes.push(history); output.append(...nodes); return nodes;
}

/** @param {HTMLElement} node */
function flowSkeleton(node) {
  node.replaceChildren();
  for (const title of ['Inputs', 'Outputs']) {
    const side = element('section', '', 'transaction-flow-side address-skeleton'); side.setAttribute('aria-hidden', 'true'); side.append(element('h3', title));
    for (let i = 0; i < 3; i++) { const row = element('div', '', 'transaction-flow-item'); row.append(placeholder('skeleton-txid'), placeholder('skeleton-address'), placeholder('skeleton-type')); side.append(row); }
    node.append(side);
  }
}

/** @param {HTMLElement} output @param {TransactionFlow} data @param {'inputs'|'outputs'} part
 * @param {string} address @param {(part:'inputs'|'outputs', offset:number) => void} load */
function flowSide(output, data, part, address, load) {
  const side = element('section', '', 'transaction-flow-side');
  const count = part === 'inputs' ? data.input_count : data.output_count;
  side.append(element('h3', `${part === 'inputs' ? 'Inputs' : 'Outputs'} · ${number(count)}`));
  const items = part === 'inputs' ? data.inputs : data.outputs;
  for (const item of items) {
    const row = element('div', '', 'transaction-flow-item');
    if (item.address === address) row.classList.add('is-current-address');
    row.append(item.address ? link(explorerUrl('address', item.address), item.address) : element('span', item.coinbase ? 'Coinbase · newly mined bitcoin' : item.value_sat === null ? 'Address unavailable' : 'No standard address'));
    if (item.txid) row.append(link(explorerUrl('transaction', item.txid), `${item.txid}:${item.index}`));
    else if (!item.coinbase) row.append(element('span', `Output ${number(item.index)}`, 'muted'));
    row.append(element('strong', item.coinbase ? 'No previous output' : item.value_sat === null ? 'Value unavailable' : btc(item.value_sat), 'mono'));
    if (item.note) row.append(element('span', item.note, 'muted'));
    side.append(row);
  }
  const offset = part === 'inputs' ? data.input_offset : data.output_offset;
  const next = part === 'inputs' ? data.next_input_offset : data.next_output_offset;
  const nav = element('div', '', 'transaction-flow-pages');
  for (const [label, page] of /** @type {[string, number | null][]} */ ([['Previous', offset ? offset - 25 : null], ['Next', next]])) {
    if (page === null) continue;
    const button = document.createElement('button'); button.type = 'button'; button.className = 'button secondary'; button.textContent = label;
    button.setAttribute('aria-label', `${label} ${part}`); button.addEventListener('click', () => load(part, page)); nav.append(button);
  }
  side.append(nav); output.append(side);
}

/** @param {import('./explorer-types.js').Snapshot<import('./explorer-types.js').AddressHistory>} value
 * @param {import('./explorer-types.js').Route} route @param {HTMLElement} output @param {AbortSignal} signal */
export function renderAddressHistory(value, route, output, signal) {
  const data = snapshot(value).data;
  if (data.address !== route.id) throw new ApiError(502);
  const {transactions, next} = addressHistoryPage(data);
  const node = panel('Transactions', 'address-history');
  node.append(element('p', '15 transactions per page · Confirmed history · Amounts show net change for this address.', 'address-history-note'));
  const list = element('div', '', 'address-transaction-list');
  // Older deployed APIs expose outpoints through the RPC transaction view.
  // Resolve just the displayed input page, sharing immutable output pages within this document.
  let hasFlowEndpoint = true, lane = 0;
  const lanes = Array.from({length: 4}, () => Promise.resolve());
  /** @type {Map<string, Promise<import('./explorer-types.js').Transaction>>} */ const previous = new Map();
  /** @param {string} path @param {AbortSignal} requestSignal @returns {Promise<import('./explorer-types.js').Snapshot<import('./explorer-types.js').Transaction>>} */
  function rpcRequest(path, requestSignal) {
    const index = lane++ % lanes.length;
    const result = lanes[index].then(() => { requestSignal.throwIfAborted(); return api(path, requestSignal); });
    lanes[index] = result.then(() => {}, () => {}); return result;
  }
  /** @param {HistoryItem} item @param {number} inputOffset @param {number} outputOffset @param {AbortSignal} requestSignal @returns {Promise<TransactionFlow>} */
  async function loadFlow(item, inputOffset, outputOffset, requestSignal) {
    if (hasFlowEndpoint) {
      try {
        return snapshot(/** @type {import('./explorer-types.js').Snapshot<TransactionFlow>} */ (await api(`transactions/${item.txid}/flow?input_offset=${inputOffset}&output_offset=${outputOffset}`, requestSignal))).data;
      } catch (error) {
        if (!(error instanceof ApiError) || error.status !== 404) throw error;
        hasFlowEndpoint = false;
      }
    }
    const params = new URLSearchParams({input_offset: String(inputOffset), output_offset: String(outputOffset), block_hash: item.block_hash});
    const data = snapshot(await rpcRequest(`transactions/${item.txid}?${params}`, requestSignal)).data;
    if (data.txid !== item.txid || !Array.isArray(data.inputs) || !Array.isArray(data.outputs) || data.inputs.length > 25 || data.outputs.length > 25) throw new ApiError(502);
    /** @type {TransactionFlow} */
    const flow = {txid: data.txid, input_count: data.input_count, output_count: data.output_count, input_offset: data.input_offset,
      output_offset: data.output_offset, next_input_offset: data.next_input_offset, next_output_offset: data.next_output_offset,
      inputs: data.inputs.map(input => ({txid: input.txid, index: input.vout ?? 0, address: null, value_sat: null, coinbase: input.txid === null})),
      outputs: data.outputs.map(output => ({txid: null, index: output.index, address: output.address, value_sat: output.value_sat, coinbase: false}))};
    const resolved = await Promise.allSettled(flow.inputs.map(async input => {
      if (!input.txid) return;
      const offset = Math.floor(input.index / 25) * 25, key = `${input.txid}:${offset}`;
      let page = previous.get(key);
      if (!page) {
        const id = input.txid;
        // explorerUrl validates the identifier before it can enter any request path.
        explorerUrl('transaction', id);
        page = rpcRequest(`transactions/${id}?output_offset=${offset}`, requestSignal).then(value => {
          const data = snapshot(value).data;
          if (data.txid !== id || data.outputs.length > 25) throw new ApiError(502);
          return data;
        });
        previous.set(key, page);
        if (previous.size > 64) previous.delete(/** @type {string} */ (previous.keys().next().value));
        void page.catch(() => { if (previous.get(key) === page) previous.delete(key); });
      }
      const output = (await page).outputs.find(output => output.index === input.index);
      if (!output) throw new ApiError(502);
      btc(output.value_sat); input.address = output.address; input.value_sat = output.value_sat;
    }));
    resolved.forEach((result, index) => {
      if (result.status === 'rejected') flow.inputs[index].note = result.reason instanceof ApiError && result.reason.status === 429
        ? 'Too many requests. Wait a minute and reopen this transaction.' : 'Input address could not load. Open its previous transaction to inspect the output.';
    });
    return flow;
  }
  for (const item of transactions) {
    const delta = BigInt(item.value_change_sat);
    const direction = delta < 0n ? 'Sent' : delta > 0n ? 'Received' : 'No net change';
    const row = document.createElement('details'); row.className = 'address-transaction';
    const head = document.createElement('summary'); head.className = 'address-transaction-head';
    head.append(icon('m9 5 7 7-7 7', 'icon transaction-chevron'));
    const arrow = element('span', '', `transaction-direction ${delta < 0n ? 'is-sent' : delta > 0n ? 'is-received' : 'is-neutral'}`);
    arrow.append(icon(delta < 0n ? 'M7 17 17 7M7 7h10v10' : delta > 0n ? 'M17 7 7 17M7 7v10h10' : 'M4 8h14l-4-4M20 16H6l4 4'));
    const info = element('div', '', 'address-transaction-info');
    const meta = element('div', '', 'address-transaction-meta');
    meta.append(element('strong', direction), element('time', time(item.block_time)), link(explorerUrl('block', item.block_hash), `Block ${number(item.block_height)}`));
    const tx = link(explorerUrl('transaction', item.txid, {block_hash: item.block_hash}), item.txid); tx.className = 'address-txid mono'; info.append(meta, tx);
    head.append(arrow, info, element('strong', btc(item.value_change_sat, true), `address-transaction-value mono ${delta < 0n ? 'is-sent' : delta > 0n ? 'is-received' : ''}`));
    const flow = element('div', '', 'transaction-flow'); flow.setAttribute('aria-live', 'polite');
    row.append(head, flow); list.append(row);
    /** @type {AbortController | undefined} */ let controller;
    let loaded = false, inputOffset = 0, outputOffset = 0;
    /** @param {'inputs'|'outputs'} [part] @param {number} [offset] */
    const load = async (part, offset = 0) => {
      controller?.abort(); controller = new AbortController(); const request = controller;
      if (part === 'inputs') inputOffset = offset; if (part === 'outputs') outputOffset = offset;
      const requestSignal = AbortSignal.any([signal, request.signal]);
      const timer = setTimeout(() => request.abort(), 30_000); flow.setAttribute('aria-busy', 'true'); flowSkeleton(flow);
      try {
        const data = await loadFlow(item, inputOffset, outputOffset, requestSignal);
        if (requestSignal.aborted || controller !== request) return;
        if (data.txid !== item.txid || data.inputs.length > 25 || data.outputs.length > 25) throw new ApiError(502);
        flow.replaceChildren(); flowSide(flow, data, 'inputs', route.id, (part, offset) => { void load(part, offset); });
        flowSide(flow, data, 'outputs', route.id, (part, offset) => { void load(part, offset); }); loaded = !data.inputs.some(input => input.note);
      } catch (error) {
        if (signal.aborted || controller !== request || !row.open) return;
        flow.replaceChildren(element('p', error instanceof ApiError ? error.message : 'Transaction details could not load. Please retry.'));
        const retry = document.createElement('button'); retry.type = 'button'; retry.className = 'button secondary'; retry.textContent = 'Retry'; retry.addEventListener('click', () => { void load(); }); flow.append(retry);
      } finally { clearTimeout(timer); if (controller === request) flow.setAttribute('aria-busy', 'false'); }
    };
    row.addEventListener('toggle', () => { if (row.open && !loaded) void load(); else if (!row.open) controller?.abort(); });
  }
  if (!transactions.length) node.append(element('p', 'No confirmed transactions for this address.'));
  node.append(list);
  const nav = element('nav', '', 'explorer-pagination'); nav.setAttribute('aria-label', 'Address transaction pages');
  if (route.after) nav.append(link(explorerUrl('address', route.id), 'Newest transactions'));
  if (next && next !== route.after) nav.append(link(explorerUrl('address', route.id, {after: next}), 'Older transactions'));
  node.append(nav); output.append(node);
}
