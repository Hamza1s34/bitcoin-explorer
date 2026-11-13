import { renderDashboard } from './explorer-dashboard.mjs';
import { api, ApiError, btc, explorerUrl, number, readRoute, readSearchQuery, searchInput, snapshot, time } from './explorer-core.mjs';
/** @typedef {import('./explorer-types.js').Route} Route */
/** @typedef {import('./explorer-types.js').Snapshot<import('./explorer-types.js').Block>} BlockSnapshot */
/** @typedef {import('./explorer-types.js').Snapshot<import('./explorer-types.js').Transaction>} TransactionSnapshot */
/** @typedef {import('./explorer-types.js').Snapshot<import('./explorer-types.js').Address>} AddressSnapshot */
/** @typedef {import('./explorer-types.js').Snapshot<import('./explorer-types.js').AddressHistory>} HistorySnapshot */

const dashboard = document.querySelector('#explorer-dashboard');
const results = document.querySelector('#explorer-results');
const form = document.querySelector('#explorer-search');
const input = document.querySelector('#explorer-query');
if (!(dashboard instanceof HTMLElement) || !(results instanceof HTMLElement) || !(form instanceof HTMLFormElement)
  || !(input instanceof HTMLInputElement)) throw new Error('Missing explorer markup');
const board = dashboard;
const output = results, search = form, query = input;
/** @type {AbortController | undefined} */
let active;

/** @param {string} tag @param {string} [text] @param {string} [className] */
function element(tag, text = '', className = '') {
  const node = document.createElement(tag);
  node.textContent = text;
  node.className = className;
  return node;
}
/** @param {string} href @param {string} text */
function link(href, text) {
  const node = document.createElement('a');
  node.href = href;
  node.textContent = text;
  return node;
}
/** @param {string} title */
function panel(title) {
  const node = element('section', '', 'explorer-panel');
  node.append(element('h2', title));
  output.append(node);
  return node;
}
/** @param {HTMLElement} node @param {[string, string | HTMLElement][]} rows */
function details(node, rows) {
  const list = element('dl', '', 'explorer-details');
  for (const [label,value] of rows) {
    const row = element('div');
    const data = element('dd');
    data.append(typeof value === 'string' ? document.createTextNode(value) : value);
    row.append(element('dt', label), data);
    list.append(row);
  }
  node.append(list);
}
/** @param {HTMLElement} node @param {string[]} headers @param {(string | HTMLElement)[][]} rows */
function table(node, headers, rows) {
  const wrap = element('div', '', 'table-wrap');
  const grid = element('table');
  const head = element('thead');
  const tr = element('tr');
  for (const header of headers) {
    const th = document.createElement('th'); th.scope = 'col'; th.textContent = header; tr.append(th);
  }
  head.append(tr);
  const body = element('tbody');
  for (const row of rows) {
    const tr = element('tr');
    for (const cell of row) {
      const td = element('td'); td.append(typeof cell === 'string' ? document.createTextNode(cell) : cell); tr.append(td);
    }
    body.append(tr);
  }
  grid.append(head,body); wrap.append(grid); node.append(wrap);
  if (!rows.length) node.append(element('p','No entries on this page.'));
}
/** @param {import('./explorer-types.js').Snapshot<unknown>} value @param {HTMLElement} node */
function source(value, node) {
  snapshot(value);
  const name = { publicnode: 'PublicNode', tatum: 'Tatum', blockstream: 'Blockstream Esplora' }[value.source];
  node.append(element('p', `Mainnet · ${name} · Updated ${time(value.updated_at)}`, 'explorer-source'));
}
/** @param {HTMLElement} node @param {[string, string][]} links */
function pages(node, links) {
  const nav = element('nav', '', 'explorer-pagination'); nav.setAttribute('aria-label','Result pages');
  for (const [href,label] of links) nav.append(link(href,label));
  node.append(nav);
}
/** @param {number} value */
function confirmations(value) { return value < 0 ? 'Outside the active chain' : value === 0 ? 'Unconfirmed' : `${number(value)} confirmations`; }
/** @param {string} id @param {string} [hint] */
function txLink(id, hint = '') { return link(explorerUrl('transaction',id,{block_hash:hint}),id); }

function skeletonPanel(title, rows = 4) {
  const node = element('section', '', 'explorer-panel skeleton-panel');
  node.append(element('h2', title));
  for (let i = 0; i < rows; i++) {
    const line = element('div', '', 'skeleton-line');
    line.append(element('i'), element('i'));
    node.append(line);
  }
  return node;
}
function dashboardSkeleton() {
  const top = element('div', '', 'dashboard-top skeleton-dashboard');
  const price = skeletonPanel('Bitcoin price', 5); price.classList.add('price-panel');
  const side = element('div', '', 'dashboard-side');
  side.append(skeletonPanel(' ', 2), skeletonPanel(' ', 2)); top.append(price, side);
  const stats = element('div', '', 'network-stats');
  for (let i = 0; i < 6; i++) stats.append(skeletonPanel(' ', 2));
  const recent = element('div', '', 'recent-grid');
  recent.append(skeletonPanel('Recent blocks', 5), skeletonPanel('Recent transactions', 5));
  board.replaceChildren(top, stats, recent);
}

/** @param {BlockSnapshot} value @param {Route} route */
function block(value, route) {
  snapshot(value); const data = value.data, header = data.header;
  const node = panel(`Block ${number(header.height)}`);
  details(node,[['Block hash',header.hash],['Status',confirmations(header.confirmations)],['Mined at',time(header.time)],
    ['Transactions',number(data.transaction_count)],['Size',`${number(data.size)} bytes`],['Weight',`${number(data.weight)} WU`],['Merkle root',header.merkleroot]]);
  source(value,node);
  /** @type {[string,string][]} */ const neighbors = [];
  if (header.previousblockhash) neighbors.push([explorerUrl('block',header.previousblockhash),'Previous block']);
  if (header.nextblockhash) neighbors.push([explorerUrl('block',header.nextblockhash),'Next block']);
  pages(node,neighbors);
  const transactions = panel(data.txids.length ? `Transactions · ${number(data.offset + 1)}–${number(data.offset + data.txids.length)} of ${number(data.transaction_count)}` : 'Transactions · no entries on this page');
  table(transactions,['Transaction ID'],data.txids.map(id => [txLink(id,header.hash)]));
  /** @type {[string,string][]} */ const navigation = [];
  if (route.offset > 0) navigation.push([explorerUrl('block',route.id,{offset:route.offset-25}),'Previous 25']);
  if (data.next_offset !== null) navigation.push([explorerUrl('block',route.id,{offset:data.next_offset}),'Next 25']);
  pages(transactions,navigation);
}

/** @param {TransactionSnapshot} value @param {Route} route */
function transaction(value, route) {
  snapshot(value); const data = value.data;
  const node = panel('Transaction');
  details(node,[['Transaction ID',data.txid],['Status',confirmations(data.confirmations)],['Total outputs',btc(data.total_output_sat)],
    ['Size',`${number(data.size)} bytes`],['Virtual size',`${number(data.vsize)} vB`],['Weight',`${number(data.weight)} WU`],
    ['Coinbase',data.coinbase ? 'Yes' : 'No'],['Signals RBF',data.signals_rbf ? 'Yes (node policy still applies)' : 'No']]);
  if (data.block_hash) details(node,[['Block',link(explorerUrl('block',data.block_hash),data.block_hash)]]);
  if (data.block_time) details(node,[['Block time',time(data.block_time)]]);
  node.append(element('p','Input values and transaction fee are unavailable in this RPC view. Total outputs are not necessarily a payment amount.'));
  source(value,node);
  const inputs = panel(`Inputs · ${number(data.input_count)} total`);
  table(inputs,['Previous transaction / output','Sequence'],data.inputs.map(item =>
    [item.txid ? link(explorerUrl('transaction',item.txid),`${item.txid}:${item.vout}`) : 'Coinbase',number(item.sequence)]));
  const outputs = panel(`Outputs · ${number(data.output_count)} total`);
  table(outputs,['Output / destination','Value'],data.outputs.map(item =>
    [item.address ? link(explorerUrl('address',item.address),`${item.index} · ${item.address}`) : `${item.index} · ${item.kind}`,btc(item.value_sat)]));
  for (const item of data.outputs) {
    if (item.kind !== 'op_return') continue;
    const note = element('details', '', 'op-return');
    note.setAttribute('open','');
    note.append(element('summary', `OP_RETURN · output ${number(item.index)}`));
    outputs.append(note);
    const value = item.op_return;
    if (!value) { note.append(element('p','Decoded data is unavailable for this snapshot. Refresh to retry.')); continue; }
    if (!/^(?:[a-f\d]{2}){0,2048}$/i.test(value.script_hex) || !/^(?:[a-f\d]{2}){0,2048}$/i.test(value.data_hex)
      || value.text !== null && (typeof value.text !== 'string' || value.text.length > 2048)) throw new ApiError(502);
    const text = element('pre', value.text ?? (value.data_bytes === 0 && !value.decode_error ? 'No data payload.' : 'Binary or non-text data. View the hex below.'), 'op-return-text');
    text.setAttribute('dir','auto');
    note.append(element('h3', value.text !== null ? 'UTF-8 text' : 'Data'), text);
    details(note, [['Pushed data (hex)', value.data_hex || '(empty)'], ['Script (hex)',value.script_hex],
      ['Payload', `${number(value.data_bytes)} bytes · ${number(value.push_count)} pushes, concatenated`], ['Script size',`${number(value.script_bytes)} bytes`]]);
    if (value.decode_error) note.append(element('p','Script data could not be fully decoded: malformed push or non-data opcode. Raw script hex is shown; partial data is not a complete message.'));
    if (value.truncated) note.append(element('p','Preview capped to 2,048 bytes per field. Larger payloads are truncated.'));
    note.append(element('p','OP_RETURN data is public and unspendable. UTF-8 text is displayed as plain text; protocol payloads may need a separate decoder.'));
  }
  /** @param {HTMLElement} node @param {'input'|'output'} part @param {number} offset @param {number|null} next */
  function navigation(node,part,offset,next) {
    /** @type {[string,string][]} */ const links = [];
    const extras = { block_hash:route.blockHash, input_offset:route.inputOffset, output_offset:route.outputOffset };
    if (offset > 0) links.push([explorerUrl('transaction',route.id,{...extras,[`${part}_offset`]:offset-25}),'Previous 25']);
    if (next !== null) links.push([explorerUrl('transaction',route.id,{...extras,[`${part}_offset`]:next}),'Next 25']);
    pages(node,links);
  }
  navigation(inputs,'input',data.input_offset,data.next_input_offset);
  navigation(outputs,'output',data.output_offset,data.next_output_offset);
}

/** @param {AddressSnapshot} value */
function address(value) {
  snapshot(value); const data = value.data;
  const node = panel('Public address');
  details(node,[['Address',data.address],['Type',data.address_type],['Confirmed balance',btc(data.confirmed_balance_sat)],
    ['Pending change',btc(data.unconfirmed_delta_sat,true)],['Total received',btc(data.total_received_sat)],['Total sent',btc(data.total_sent_sat)],
    ['Confirmed transactions',number(data.confirmed_transactions)],['Pending transactions',number(data.unconfirmed_transactions)],['Confirmed unspent outputs',number(data.confirmed_utxos)]]);
  node.append(element('p','An address is not an entire wallet. Pending change can be negative and may change before confirmation.'));
  source(value,node);
}
/** @param {HistorySnapshot} value @param {Route} route */
function history(value,route) {
  snapshot(value); const data = value.data;
  const node = panel('Confirmed address history');
  node.append(element('p','25 transactions per page. Value change is net received minus spent for this address. Pending transactions are counted in the summary above.'));
  table(node,['Transaction ID','Block','Value change'],data.transactions.map(item =>
    [txLink(item.txid,item.block_hash),link(explorerUrl('block',item.block_hash),number(item.block_height)),btc(item.value_change_sat,true)]));
  source(value,node);
  /** @type {[string,string][]} */ const navigation = [];
  if (route.after) navigation.push([explorerUrl('address',route.id),'Newest transactions']);
  if (data.next_cursor && data.next_cursor !== route.after) navigation.push([explorerUrl('address',route.id,{after:data.next_cursor}),'Older transactions']);
  pages(node,navigation);
}

/** @param {(signal:AbortSignal) => Promise<void>} operation */
async function run(operation) {
  active?.abort(); const controller = new AbortController(); active = controller;
  const timer = setTimeout(() => controller.abort(new Error('timeout')),30_000);
  output.replaceChildren(skeletonPanel('Loading results', 5)); output.setAttribute('aria-busy','true');
  try {
    await operation(controller.signal);
  } catch (error) {
    if (active !== controller) return;
    if (controller.signal.aborted && controller.signal.reason?.message !== 'timeout') return;
    if (!output.children.length) panel('Unable to load data').append(element('p','Data could not be loaded. Try your search again.'));
  } finally {
    clearTimeout(timer);
    if (active === controller) output.setAttribute('aria-busy','false');
  }
}

/** @type {AbortController | undefined} */
let dashboardController;
/** @type {Promise<void> | undefined} */
let dashboardJob;
/** @param {boolean} [force] */
function loadDashboard(force = false) {
  if (dashboardJob && !force) return dashboardJob;
  dashboardController?.abort();
  const controller = new AbortController(); dashboardController = controller;
  const timer = setTimeout(() => controller.abort(), 30_000);
  board.setAttribute('aria-busy','true'); dashboardSkeleton();
  dashboardJob = (async () => {
    const [network, market] = await Promise.allSettled([
      api('overview',controller.signal), api('market',controller.signal)
    ]);
    if (controller.signal.aborted) {
      if (dashboardController === controller) renderDashboard(board,null,null);
      throw new ApiError(503);
    }
    try {
      renderDashboard(board, network.status === 'fulfilled' ? network.value : null, market.status === 'fulfilled' ? market.value : null);
    } catch (error) {
      renderDashboard(board, null, market.status === 'fulfilled' ? market.value : null);
      throw error;
    }
    if (network.status === 'rejected') throw network.reason;
  })().finally(() => {
    clearTimeout(timer);
    if (dashboardController === controller) board.setAttribute('aria-busy','false');
  });
  return dashboardJob;
}
/** @param {boolean} [force] */
async function load(force = false) {
  await run(async signal => {
    if (location.search) document.querySelector('meta[name="robots"]')?.setAttribute('content','noindex, follow');
    const searchQuery = readSearchQuery(location.search);
    if (searchQuery !== null) {
      query.value = searchQuery;
      await resolveSearch(searchQuery,signal,true);
      return;
    }
    const route = readRoute(location.search);
    query.value = route.id;
    const robots = document.querySelector('meta[name="robots"]');
    robots?.setAttribute('content',route.kind === 'overview' ? 'index, follow' : 'noindex, follow');
    if (route.kind === 'overview') { await loadDashboard(force); return; }
    // Dashboard failures are visible there; entity lookups remain independent.
    void loadDashboard(force).catch(() => {});
    if (route.kind === 'block') block(await api(`blocks/${route.id}?offset=${route.offset}`,signal),route);
    else if (route.kind === 'transaction') {
      const params = new URLSearchParams({input_offset:String(route.inputOffset),output_offset:String(route.outputOffset)});
      if (route.blockHash) params.set('block_hash',route.blockHash);
      transaction(await api(`transactions/${route.id}?${params}`,signal),route);
    } else {
      const id = encodeURIComponent(route.id);
      address(await api(`addresses/${id}`,signal));
      // Retain a successful balance summary when the separate history lookup fails.
      try { history(await api(`addresses/${id}/transactions${route.after ? `?after=${route.after}` : ''}`,signal),route); }
      catch (error) {
        if (signal.aborted) throw error;
        panel('History unavailable').append(element('p','The address summary loaded, but history could not be retrieved. Refresh to retry.'));
        throw error;
      }
    }
  });
}
/** @param {string} value @param {AbortSignal} signal @param {boolean} [replace] */
async function resolveSearch(value,signal,replace=false) {
  const id = searchInput(value);
  const result = await api('search?q='+encodeURIComponent(id),signal);
  /** @type {{kind:'block'|'transaction'|'address';id:string}} */ const found = result;
  if (!found || !['block','transaction','address'].includes(found.kind)) throw new ApiError(502);
  const url = explorerUrl(found.kind,found.id);
  if (replace) location.replace(url);
  else location.assign(url);
}
search.addEventListener('submit',event => {
  event.preventDefault();
  void run(async signal => {
    await resolveSearch(query.value,signal);
  });
});
document.querySelector('.explorer-workspace')?.addEventListener('click', event => {
  if (!(event instanceof MouseEvent) || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
  const anchor = event.target instanceof Element ? event.target.closest('a') : null;
  if (!(anchor instanceof HTMLAnchorElement) || anchor.target || anchor.hasAttribute('download')) return;
  const url = new URL(anchor.href);
  if (url.origin !== location.origin || url.pathname !== location.pathname) return;
  event.preventDefault();
  window.history.pushState(null,'',url);
  void load();
  output.focus({preventScroll:true});
  output.scrollIntoView({block:'start'});
});
window.addEventListener('popstate',() => { void load(); });
window.addEventListener('pagehide',() => { active?.abort(); dashboardController?.abort(); });
void load();
