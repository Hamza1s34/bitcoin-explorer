import assert from 'node:assert/strict';
import test from 'node:test';
import { api, ApiError, btc, compact, decimal, explorerUrl, number, readRoute, readSearchQuery, searchInput, snapshot, time } from '../site/assets/explorer-core.mjs';
import { addressHistoryPage, usd } from '../site/assets/explorer-address.mjs';

const hash = '0123456789abcdef'.repeat(4);
const address = '1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa';

test('address USD estimates use current decimal prices and round exactly to cents', () => {
  assert.equal(usd('100000000', '85328.85'), '$85,328.85');
  assert.equal(usd('9007199254740993', '1'), '$90,071,992.55');
  assert.equal(usd('500000', '1'), '$0.01');
  assert.equal(usd('499999', '1'), '$0.00');
  assert.equal(usd('0', '85328.85'), '$0.00');
  assert.equal(usd('-100000000', '85328.85'), '-$85,328.85');
  for (const price of ['NaN', 'Infinity', '1e5', '-1']) assert.throws(() => usd('1', price));
});

test('15-row address pages continue after the last displayed transaction without skipping provider rows', () => {
  const items = Array.from({length: 31}, (_, i) => ({txid: i.toString(16).padStart(64, '0')}));
  const seen = [];
  let start = 0;
  while (start < items.length) {
    const providerPage = items.slice(start, start + 25);
    const page = addressHistoryPage({transactions: providerPage, next_cursor: providerPage.length === 25 ? providerPage.at(-1).txid : null});
    assert.ok(page.transactions.length <= 15);
    seen.push(...page.transactions);
    if (page.next === null) break;
    start = items.findIndex(item => item.txid === page.next) + 1;
  }
  assert.deepEqual(seen, items);
  assert.deepEqual(addressHistoryPage({transactions: [], next_cursor: null}), {transactions: [], next: null});
  assert.throws(() => addressHistoryPage({transactions: items, next_cursor: null}), ApiError);
  assert.throws(() => addressHistoryPage({transactions: [], next_cursor: 'bad'}), ApiError);
});

test('market decimals and compact units remain exact without scientific notation', () => {
  assert.equal(decimal('1700153768948.50'), '1,700,153,768,948.50');
  assert.equal(compact('1700153768948.50'), '1.70 trillion');
  assert.equal(decimal('19970852.00123456',8), '19,970,852.00123456');
  assert.equal(compact('19970852.00123456'), '19.97 million');
  assert.equal(decimal('9007199254740993.995'), '9,007,199,254,740,994.00');
  assert.equal(decimal('0.009'), '0.01');
  assert.equal(compact('150000000000000.00'), '150.00 trillion');
  assert.equal(decimal('999.5',0), '1,000');
  for (const value of ['1e12', 'NaN', 'Infinity','-1','.1','1.',null,123]) assert.throws(() => decimal(value));
});

test('amounts remain exact above Number.MAX_SAFE_INTEGER and pending spends remain negative', () => {
  assert.equal(btc('1'),'0.00000001 BTC');
  assert.equal(btc('100000000'),'1.00000000 BTC');
  assert.equal(btc('9007199254740993'),'90071992.54740993 BTC');
  assert.equal(btc('18446744073709551615'),'184467440737.09551615 BTC');
  assert.equal(btc('-123',true),'-0.00000123 BTC');
  assert.equal(btc('123',true),'+0.00000123 BTC');
  assert.equal(btc('0',true),'0.00000000 BTC');
  for (const value of ['1.5','NaN','Infinity','1e8','',null,100]) assert.throws(() => btc(value));
});

test('search rejects phrases, private key encodings, other networks and unsafe input shapes', () => {
  for (const value of [hash,address,'0','4294967295',' 123 ']) assert.equal(searchInput(value),value.trim());
  for (const value of ['4294967296','-1','12.5','<script>alert(1)</script>','words '.repeat(12),'tb1q123','L'.repeat(52),'xprv'+ '1'.repeat(100)])
    assert.throws(() => searchInput(value),ApiError);
});

test('routes preserve public identifiers, block hints and independent pagination', () => {
  assert.equal(readRoute('').kind,'overview');
  const block = readRoute('?block=0&offset=25');
  assert.equal(block.id,'0'); assert.equal(block.offset,25);
  const tx = readRoute('?tx='+hash+'&block_hash='+hash+'&input_offset=25&output_offset=50');
  assert.equal(tx.kind,'transaction'); assert.equal(tx.inputOffset,25); assert.equal(tx.outputOffset,50);
  assert.equal(tx.blockHash,hash);
  const history = readRoute('?address='+address+'&after='+hash);
  assert.equal(history.after,hash);
  for (const query of ['?tx=1','?block='+address,'?tx='+hash+'&offset=25','?block=1&block=2','?block=1&offset=26','?block=1&offset=100025','?address='+address+'&after=bad','?tx='+hash+'&address='+address,'?q=phrase','?block=1&token=secret'])
    assert.throws(() => readRoute(query),ApiError,query);
  assert.equal(explorerUrl('transaction',hash,{input_offset:25,output_offset:0,block_hash:hash}),`/bitcoin-explorer/?tx=${hash}&input_offset=25&block_hash=${hash}`);
  assert.throws(() => explorerUrl('transaction','javascript:alert(1)'),ApiError);
});

test('homepage queries accept one public identifier and reject mixed or secret inputs', () => {
  for (const value of ['0','123',hash,address]) assert.equal(readSearchQuery('?'+new URLSearchParams({q:value})),value);
  assert.equal(readSearchQuery(''),null);
  assert.equal(readSearchQuery('?block=123'),null);
  for (const query of ['?q=', '?q=words+must+stay+private', '?q=1&q=2', '?q=1&block=2', '?q=1&token=secret', '?q=tb1q123']) {
    assert.throws(() => readSearchQuery(query),ApiError,query);
  }
});

test('snapshot metadata, counts and timestamps reject unsupported or malformed values', () => {
  const value = {network:'mainnet',source:'blockstream',updated_at:1700000000,data:{}};
  assert.equal(snapshot(value),value);
  assert.equal(time(1700000000),'2023-11-14 22:13:20 UTC');
  assert.equal(number(1000),'1,000');
  for (const value of [-1,NaN,Infinity,Number.MAX_SAFE_INTEGER+1]) assert.throws(() => number(value));
  assert.throws(() => snapshot({...value,network:'testnet'}),ApiError);
  assert.throws(() => snapshot({...value,source:'unknown'}),ApiError);
  assert.throws(() => time(0));
});

test('API uses only same-origin paths and reports failure without echoing server bodies', async context => {
  let options;
  const controller = new AbortController();
  context.mock.method(globalThis,'fetch',async (url,init) => {
    assert.equal(url,'/api/v1/explorer/overview'); options = init;
    return new Response('{"ok":true}',{status:200,headers:{'Content-Type':'application/json'}});
  });
  assert.deepEqual(await api('overview',controller.signal),{ok:true});
  assert.equal(options.signal,controller.signal); assert.equal(options.credentials,'omit');
  assert.equal(options.cache,'no-store'); assert.equal(options.referrerPolicy,'no-referrer');
  for (const status of [400,404,429,502,503]) {
    context.mock.method(globalThis,'fetch',async () => new Response('upstream credential must not be exposed',{status}));
    await assert.rejects(api('overview',controller.signal), error => {
      assert.ok(error instanceof ApiError); assert.equal(error.status,status);
      assert.doesNotMatch(error.message,/credential/); return true;
    });
  }
});
