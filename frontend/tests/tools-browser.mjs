// Isolated browser checks use local assets and bounded network fixtures only.
// No real transaction is broadcast. No secrets or generated keys are printed.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { readFileSync, existsSync, mkdtempSync, mkdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve, extname } from 'node:path';
import { fileURLToPath } from 'node:url';

const site = fileURLToPath(new URL('../site/',import.meta.url));
const catalog = JSON.parse(readFileSync(new URL('../../backend/tools-core/catalog.json',import.meta.url),'utf8'));
const leakedRequests = [];
const server = createServer((request,response) => {
  const path = new URL(request.url,'http://localhost').pathname;
  if (path.startsWith('/api/')) { leakedRequests.push(path); response.writeHead(404); response.end(); return; }
  const file = resolve(site,'.'+decodeURIComponent(path)+(path.endsWith('/')?'index.html':''));
  if (!file.startsWith(site) || !existsSync(file)) { response.writeHead(404); response.end(); return; }
  response.setHeader('Content-Type',{'.html':'text/html','.mjs':'text/javascript','.js':'text/javascript','.wasm':'application/wasm','.css':'text/css'}[extname(file)]??'application/octet-stream');
  response.end(readFileSync(file));
});
await new Promise(resolve => server.listen(0,'127.0.0.1',resolve));
const origin = `http://127.0.0.1:${server.address().port}`;
const profile = mkdtempSync(join(tmpdir(),'qbitcoin-tools-browser-'));
const downloads = join(profile,'downloads'); mkdirSync(downloads);
const chrome = spawn(process.env.CHROME_BIN??'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',[
  '--headless=new','--disable-gpu','--no-first-run','--no-default-browser-check','--disable-background-networking',
  '--remote-debugging-port=0','--user-data-dir='+profile,'about:blank',
],{stdio:'ignore'});
const pause = ms => new Promise(resolve=>setTimeout(resolve,ms));
const ADDRESS='1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa', TXID='ab'.repeat(32);
const MNEMONIC='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about';
const KEY='0'.repeat(63)+'1', PUBLIC='0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798';
const WIF='KwDiBf89QgGbjEhKnhXJuH7LrciVrZi3qYjgd9M7rFU73sVHnoWn';
const tx='0200000001'+'01'.repeat(32)+'0000000000ffffffff0184030000000000000000000000';
const opaquePsbtPayload=Buffer.from('private-test-payload','utf8');
const psbt='70736274ff0100'+(tx.length/2).toString(16).padStart(2,'0')+tx+'0150'+opaquePsbtPayload.length.toString(16).padStart(2,'0')+opaquePsbtPayload.toString('hex')+'000000';
const inputs={
  'brain-wallet-generator':{phrase:'abc'},
  'multi-coin-wallet-generator':{coins:['bitcoin','ethereum','solana','litecoin','dogecoin','tron','cosmos']},
  'bitcoin-address-generator':{public_key:PUBLIC},'private-key-to-address':{private_key_hex:KEY},
  'bip39-seed-phrase-validator':{mnemonic:MNEMONIC},'mnemonic-to-seed':{mnemonic:MNEMONIC,passphrase:'TREZOR'},
  'hd-wallet-derivation':{seed_hex:'000102030405060708090a0b0c0d0e0f'},
  'wif-converter':{value:WIF,network:'mainnet'},
  'xpub-xprv-decoder':{key:'xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi',network:'mainnet'},
  'bitcoin-transaction-decoder':{hex:tx},'bitcoin-txid-calculator':{hex:tx},'bitcoin-transaction-size-calculator':{hex:tx},
  'bitcoin-transaction-broadcast':{hex:tx},'psbt-decoder':{psbt},'psbt-combine-finalize':{psbts:[psbt,psbt]},
  'bitcoin-script-decoder':{hex:'76a914751e76e8199196d454941c45d1b3a323f1433bd688ac'},
  'bitcoin-utxo-checker':{txid:TXID},'bitcoin-message-sign-verify':{operation:'sign',message:'Browser fixture',wif:WIF,network:'mainnet'},
  'bitcoin-uri-generator':{address:ADDRESS},'bitcoin-qr-code-generator':{address:ADDRESS},'bitcoin-address-validator':{address:ADDRESS},
  'bitcoin-balance-checker':{address:ADDRESS},'bitcoin-price-calculator':{price_per_btc:'50000.00'},
  'bech32-decoder':{address:'bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4'},'base58check-decoder':{value:ADDRESS},
};
let ws, failure=0;
const errors=[],requests=[];
try {
  let port;
  for(let i=0;i<100;i++) { if(existsSync(join(profile,'DevToolsActivePort'))) {port=Number(readFileSync(join(profile,'DevToolsActivePort'),'utf8').split('\n')[0]);break;} await pause(100); }
  assert.ok(port,'Chrome debugger started');
  const target=await(await fetch(`http://127.0.0.1:${port}/json/new?about:blank`,{method:'PUT'})).json();
  ws=new WebSocket(target.webSocketDebuggerUrl);await new Promise((resolve,reject)=>{ws.onopen=resolve;ws.onerror=reject;});
  let sequence=0;const pending=new Map();
  const send=(method,params={})=>new Promise((resolve,reject)=>{const id=++sequence;const timer=setTimeout(()=>{pending.delete(id);reject(new Error(method+' timed out'));},30000);pending.set(id,{resolve,reject,timer});ws.send(JSON.stringify({id,method,params}));});
  ws.onmessage=event=>{
    const m=JSON.parse(event.data);
    if(m.id&&pending.has(m.id)){const p=pending.get(m.id);pending.delete(m.id);clearTimeout(p.timer);m.error?p.reject(m.error):p.resolve(m.result);}
    if(m.method==='Runtime.exceptionThrown')errors.push(m.params.exceptionDetails.text);
    if(m.method==='Fetch.requestPaused'){
      const {requestId,request}=m.params;const slug=new URL(request.url).pathname.split('/').at(-1);const data=JSON.parse(request.postData??'{}');requests.push({slug,data});
      const snap=value=>({network:'mainnet',source:'publicnode',updated_at:1700000000,data:value});
      let result;
      if(slug==='bitcoin-transaction-broadcast') result=data.confirmed?{txid:TXID,broadcast:true,network:'mainnet'}:{txid:TXID,fee_sat:'100',network:'mainnet',outputs:[{value_sat:'900',address:ADDRESS,script_pubkey:'<img src=x onerror="window.injected=true">'}],confirmation_required:true,broadcast:false};
      else if(slug==='bitcoin-balance-checker')result=snap({confirmed_balance_sat:'100000001',unconfirmed_delta_sat:'-1'});
      else if(slug==='bitcoin-utxo-checker')result=snap({txid:TXID,vout:0,unspent:true,value_sat:'1000',confirmations:1});
      else result={mempool:snap({transactions:123,vbytes:10000}),fees:[],warnings:[]};
      void send('Fetch.fulfillRequest',{requestId,responseCode:failure||200,responseHeaders:[{name:'Content-Type',value:'application/json'}],body:Buffer.from(JSON.stringify(failure?{status:failure===429?'rate_limited':'upstream_unavailable'}:result)).toString('base64')});
    }
  };
  await send('Page.enable');await send('Runtime.enable');await send('Fetch.enable',{patterns:[{urlPattern:'*/api/v1/tools/*'}]});
  await send('Browser.setDownloadBehavior',{behavior:'allow',downloadPath:downloads});
  const evaluate=async expression=>{const r=await send('Runtime.evaluate',{expression,awaitPromise:true,returnByValue:true});if(r.exceptionDetails)throw new Error('Browser evaluation: '+r.exceptionDetails.text);return r.result.value;};
  async function navigate(slug){
    await send('Page.navigate',{url:`${origin}/tools/${slug}/`});
    for(let i=0;i<100;i++){
      await pause(50);
      try{if(await evaluate(`location.pathname==='/tools/${slug}/' && document.querySelector('#tool-form')?.querySelector('fieldset').disabled===false`))return;}catch{}
    }
    throw new Error('Tool page did not load: '+slug);
  }
  async function submit(slug,values={}){
    await evaluate(`(()=>{const f=document.querySelector('#tool-form');for(const[k,v]of Object.entries(${JSON.stringify(values)})){const e=f.elements.namedItem(k);if(!e)throw new Error('Missing control');if(Array.isArray(v)&&e.length&&[...e].every(c=>c.dataset.kind==='multi-select'))for(const c of e)c.checked=v.includes(c.value);else if(e.type==='checkbox')e.checked=v;else e.value=Array.isArray(v)?v.join('\\n'):String(v);}f.requestSubmit();})()`);
    for(let i=0;i<300;i++){await pause(30);const status=await evaluate("document.querySelector('#tool-status').textContent");if(status!=='Working…')return status;}
    throw new Error('Tool calculation did not finish: '+slug);
  }
  async function downloadJSON(tool) {
    const file = join(downloads,`${tool}-result.json`); rmSync(file,{force:true});
    await evaluate("document.querySelector('#tool-download').click()");
    for(let i=0;i<150&&!existsSync(file);i++)await pause(30);
    assert.ok(existsSync(file),'JSON file downloaded: '+tool);
    const envelope = JSON.parse(readFileSync(file,'utf8'));
    assert.deepEqual(Object.keys(envelope).sort(),['result','schema_version','tool']);
    assert.equal(envelope.schema_version,1);assert.equal(envelope.tool,tool);
    assert.equal(typeof envelope.result,'object');
    return envelope.result;
  }
  const exportSlugs = new Set(['bitcoin-wallet-generator','multi-coin-wallet-generator','brain-wallet-generator','hd-wallet-derivation','wif-converter','bitcoin-transaction-decoder','psbt-decoder','psbt-combine-finalize','btc-satoshi-converter']);
  for(const spec of catalog){
    await navigate(spec.slug);
    assert.equal(await evaluate("document.querySelector('#tool-export').offsetParent===null"),true,'No export before calculation');
    const before=requests.length;
    const status=await submit(spec.slug,inputs[spec.slug]);
    assert.match(status,spec.slug==='bitcoin-transaction-broadcast'?/Review all outputs/:/^Complete\.$/,spec.slug);
    if(spec.execution!=='network')assert.equal(requests.length,before,'Local data never reaches API: '+spec.slug);
    assert.equal(await evaluate('localStorage.length+sessionStorage.length'),0,'No wallet storage');
    assert.equal(await evaluate('document.documentElement.scrollWidth>innerWidth'),false,spec.slug+' fits desktop');
    assert.equal(await evaluate("document.querySelector('#tool-export').hidden"),false,'Completed result can be exported: '+spec.slug);
    if(exportSlugs.has(spec.slug)){
      const exported = await downloadJSON(spec.slug);
      if(exported.secret||exported.may_contain_secret||exported.psbt)assert.match(await evaluate("document.querySelector('#tool-export-note').textContent"),/unencrypted wallet secrets/);
      if(spec.slug==='psbt-combine-finalize')assert.ok(Buffer.from(exported.psbt,'base64').includes(opaquePsbtPayload),'Opaque PSBT data remains in the warned local export');
      if(spec.slug==='multi-coin-wallet-generator'){
        assert.deepEqual(exported.wallets.map(wallet=>wallet.coin),inputs[spec.slug].coins);
        assert.equal(exported.mnemonic.split(' ').length,12);
        assert.ok(exported.wallets.every(wallet=>wallet.network==='mainnet'&&wallet.path.startsWith('m/')));
      }
      if(spec.slug==='brain-wallet-generator'){
        assert.equal(exported.private_key_hex,'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad');
        assert.equal(exported.phrase,undefined);assert.equal(exported.mnemonic,undefined);
      }
      if(spec.slug==='hd-wallet-derivation')assert.equal(exported.seed_hex,undefined,'HD public export excludes the input seed');
    }
    if(spec.slug==='bitcoin-qr-code-generator'){
      assert.equal(await evaluate("document.querySelector('canvas').width>0"),true);
      const decoded=await evaluate("(async()=>{if(typeof BarcodeDetector==='undefined')return null;const d=new BarcodeDetector({formats:['qr_code']});return(await d.detect(document.querySelector('canvas')))[0]?.rawValue??null;})()");
      if(decoded!==null)assert.equal(decoded,`bitcoin:${ADDRESS}`);
    }
    if(spec.slug==='bitcoin-transaction-broadcast'){
      assert.equal(requests.at(-1).data.confirmed,undefined,'Review does not broadcast');
      assert.equal(await evaluate("document.querySelector('#broadcast-send').disabled"),true);
      assert.equal(await evaluate("Boolean(window.injected||document.querySelector('#tool-results img'))"),false,'Results cannot inject HTML');
      await evaluate("document.querySelector('#broadcast-reviewed').click();document.querySelector('#broadcast-send').click()");
      for(let i=0;i<100;i++){await pause(30);if(await evaluate("document.querySelector('#tool-status').textContent==='Transaction submitted.'"))break;}
      assert.equal(requests.at(-1).data.confirmed,true);assert.equal(requests.at(-1).data.reviewed_txid,TXID);assert.equal(requests.at(-1).data.reviewed_fee_sat,'100');
    }
    await evaluate("document.querySelector('#tool-form').reset()");
    assert.equal(await evaluate("document.querySelector('#tool-results').textContent"),'','Clear removes results');
    assert.equal(await evaluate("document.querySelector('#tool-export').offsetParent===null"),true,'Clear hides export');
    assert.equal(await evaluate("[...document.querySelectorAll('#tool-form textarea,input:not([type=hidden]):not([type=checkbox])')].every(e=>e.value==='')"),true,'Clear removes inputs');
  }
  for(const width of [1440,390,320]){
    await send('Emulation.setDeviceMetricsOverride',{width,height:1000,deviceScaleFactor:1,mobile:width<500});
    for(const slug of ['btc-satoshi-converter','bitcoin-wallet-generator','multi-coin-wallet-generator','brain-wallet-generator','hd-wallet-derivation','bitcoin-qr-code-generator','bitcoin-transaction-broadcast']){
      await navigate(slug);await submit(slug,inputs[slug]);assert.equal(await evaluate('document.documentElement.scrollWidth>innerWidth'),false,slug+' fits '+width);
    }
  }
  await navigate('bitcoin-transaction-broadcast');await submit('bitcoin-transaction-broadcast',inputs['bitcoin-transaction-broadcast']);
  await evaluate("document.querySelector('#tool-hex').value='changed';document.querySelector('#tool-hex').dispatchEvent(new Event('input',{bubbles:true}))");
  assert.equal(await evaluate("document.querySelector('#broadcast-confirmation').hidden"),true,'Changed transaction invalidates review');
  assert.equal(await evaluate("document.querySelector('#tool-export').hidden"),true,'Changed input invalidates export');
  for(const code of [429,503]){failure=code;await navigate('bitcoin-mempool');assert.match(await submit('bitcoin-mempool'),code===429?/Rate Limited/:/Upstream Unavailable/);}failure=0;
  await navigate('bitcoin-transaction-broadcast');await submit('bitcoin-transaction-broadcast',inputs['bitcoin-transaction-broadcast']);
  failure=503;
  await evaluate("document.querySelector('#broadcast-reviewed').click();document.querySelector('#broadcast-send').click()");
  for(let i=0;i<100;i++){await pause(30);if(await evaluate("document.querySelector('#tool-status').textContent.includes('Submission status is uncertain')"))break;}
  assert.match(await evaluate("document.querySelector('#tool-status').textContent"),/Check the transaction ID in the explorer before retrying/);
  failure=0;
  await navigate('private-key-to-address');const before=requests.length;
  assert.match(await submit('private-key-to-address',{private_key_hex:'00'.repeat(32)}),/Invalid Private Key/);assert.equal(requests.length,before);
  assert.equal(await evaluate("document.querySelector('#tool-export').hidden"),true,'Failed calculation has no export');
  await navigate('btc-to-satoshi');assert.equal(await submit('btc-to-satoshi'),'Complete.');
  await navigate('evm-wallet-generator');
  const evmRequests=requests.length;
  assert.equal(await submit('evm-wallet-generator'),'Complete.');
  assert.equal(await evaluate("document.querySelector('#tool-form').dataset.tool"),'ethereum-wallet-generator');
  assert.equal(await evaluate("document.querySelector('#tool-results').textContent.includes('0x')"),true,'EVM page generates Ethereum account output');
  assert.equal(requests.length,evmRequests,'EVM generation never calls the API');
  assert.equal(await evaluate('localStorage.length+sessionStorage.length'),0);
  await evaluate("document.querySelector('#tool-form').reset()");
  assert.equal(await evaluate("document.querySelector('#tool-results').textContent"),'');
  await navigate('brain-wallet-generator');
  assert.match(await evaluate('document.body.textContent'),/Brain wallets are unsafe for real funds/);
  const localRequests = requests.length;
  assert.equal(await submit('brain-wallet-generator',{phrase:'abc',network:'mainnet'}),'Complete.');
  await evaluate("document.querySelector('#tool-hash_algorithm').value='ripemd160-sha256';document.querySelector('#tool-hash_algorithm').dispatchEvent(new Event('input',{bubbles:true}))");
  assert.equal(await evaluate("document.querySelector('#tool-export').hidden"),true,'Hash change clears the old export');
  assert.equal(await evaluate("document.querySelector('#tool-results').textContent"),'');
  assert.equal(await submit('brain-wallet-generator'),'Complete.');
  const brainExport = await downloadJSON('brain-wallet-generator');
  assert.equal(brainExport.hash_algorithm,'ripemd160-sha256');
  assert.equal(brainExport.compressed.address,'13CuLyQzNF82PmY5kuNXBNwxty5BVwLK6o');
  assert.equal(brainExport.uncompressed.address,'1LnpnHYivdG4UJo4LLHC6fAcrqvHwejPnJ');
  await evaluate("(()=>{const original=URL.createObjectURL;URL.createObjectURL=()=>{throw new Error('private-sentinel')};document.querySelector('#tool-download').click();URL.createObjectURL=original;})()");
  assert.equal(await evaluate("document.querySelector('#tool-status').textContent"),'JSON download could not start. Try again.','Export errors do not echo secrets');
  await navigate('multi-coin-wallet-generator');
  assert.match(await submit('multi-coin-wallet-generator',{coins:[]}),/Select at least one coin/);
  assert.equal(await evaluate("document.querySelector('#tool-export').hidden"),true);
  assert.equal(await submit('multi-coin-wallet-generator',{coins:['solana','cosmos']}),'Complete.');
  const selectedExport = await downloadJSON('multi-coin-wallet-generator');
  assert.deepEqual(selectedExport.wallets.map(wallet=>wallet.coin),['solana','cosmos']);
  await navigate('hd-wallet-derivation');
  assert.equal(await evaluate("Boolean(document.querySelector('#tool-random-seed').compareDocumentPosition(document.querySelector('#tool-seed_hex'))&Node.DOCUMENT_POSITION_FOLLOWING)"),true,'Generate button is above the seed field');
  await evaluate("document.querySelector('#tool-random-seed').click()");
  const firstSeed = await evaluate("document.querySelector('#tool-seed_hex').value");
  assert.ok(/^[0-9a-f]{64}$/.test(firstSeed),'CSPRNG generates 32-byte hex seed');
  assert.equal(await submit('hd-wallet-derivation'),'Complete.');
  const hdExport = await downloadJSON('hd-wallet-derivation');
  assert.equal(hdExport.seed_hex,undefined);assert.equal(hdExport.addresses.length,5);
  await evaluate("document.querySelector('#tool-random-seed').click()");
  const secondSeed = await evaluate("document.querySelector('#tool-seed_hex').value");
  assert.ok(firstSeed!==secondSeed,'Every click creates fresh random seed');
  assert.equal(await evaluate("document.querySelector('#tool-export').hidden"),true,'New seed invalidates old export');
  assert.equal(await evaluate("document.querySelector('#tool-results').textContent"),'');
  await evaluate("document.querySelector('#tool-form').reset();crypto.getRandomValues=()=>{throw new Error('private-sentinel')};document.querySelector('#tool-random-seed').click()");
  assert.match(await evaluate("document.querySelector('#tool-status').textContent"),/Secure randomness is unavailable/);
  assert.equal(await evaluate("document.querySelector('#tool-seed_hex').value"),'','Unavailable CSPRNG has no weak fallback');
  assert.equal(await evaluate('localStorage.length+sessionStorage.length'),0);
  assert.equal(requests.length,localRequests,'Brain, multi-coin, HD and downloads never use the API');
  assert.deepEqual(errors,[],'No browser exceptions');assert.deepEqual(leakedRequests,[],'No unmocked API requests');
  console.log('Tools: 40 interactive pages, local WASM, both brain hashes, selected coins, JSON files, random HD seeds, wallet privacy, QR, explicit broadcast, stale-result rejection, errors and 3 viewports verified.');
}finally{
  ws?.close();chrome.kill('SIGTERM');
  await Promise.race([new Promise(resolve=>chrome.once('exit',resolve)),pause(1000)]);
  await new Promise(resolve=>server.close(resolve));rmSync(profile,{recursive:true,force:true,maxRetries:10,retryDelay:100});
}
