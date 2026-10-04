// Isolated browser checks use local assets and bounded network fixtures only.
// No real transaction is broadcast. No secrets or generated keys are printed.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { readFileSync, existsSync, mkdtempSync, rmSync } from 'node:fs';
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
const psbt='70736274ff0100'+(tx.length/2).toString(16).padStart(2,'0')+tx+'000000';
const inputs={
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
    await evaluate(`(()=>{const f=document.querySelector('#tool-form');for(const[k,v]of Object.entries(${JSON.stringify(values)})){const e=f.elements.namedItem(k);if(!e)throw new Error('Missing control');if(e.type==='checkbox')e.checked=v;else e.value=Array.isArray(v)?v.join('\\n'):String(v);}f.requestSubmit();})()`);
    for(let i=0;i<300;i++){await pause(30);const status=await evaluate("document.querySelector('#tool-status').textContent");if(status!=='Working…')return status;}
    throw new Error('Tool calculation did not finish: '+slug);
  }
  for(const spec of catalog.filter(s=>s.execution!=='education')){
    await navigate(spec.slug);
    const before=requests.length;
    const status=await submit(spec.slug,inputs[spec.slug]);
    assert.match(status,spec.slug==='bitcoin-transaction-broadcast'?/Review all outputs/:/^Complete\.$/,spec.slug);
    if(spec.execution!=='network')assert.equal(requests.length,before,'Local data never reaches API: '+spec.slug);
    assert.equal(await evaluate('localStorage.length+sessionStorage.length'),0,'No wallet storage');
    assert.equal(await evaluate('document.documentElement.scrollWidth>innerWidth'),false,spec.slug+' fits desktop');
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
    assert.equal(await evaluate("[...document.querySelectorAll('#tool-form textarea,input:not([type=hidden]):not([type=checkbox])')].every(e=>e.value==='')"),true,'Clear removes inputs');
  }
  for(const width of [1440,390,320]){
    await send('Emulation.setDeviceMetricsOverride',{width,height:1000,deviceScaleFactor:1,mobile:width<500});
    for(const slug of ['btc-satoshi-converter','bitcoin-wallet-generator','bitcoin-qr-code-generator','bitcoin-transaction-broadcast']){
      await navigate(slug);await submit(slug,inputs[slug]);assert.equal(await evaluate('document.documentElement.scrollWidth>innerWidth'),false,slug+' fits '+width);
    }
  }
  await navigate('bitcoin-transaction-broadcast');await submit('bitcoin-transaction-broadcast',inputs['bitcoin-transaction-broadcast']);
  await evaluate("document.querySelector('#tool-hex').value='changed';document.querySelector('#tool-hex').dispatchEvent(new Event('input',{bubbles:true}))");
  assert.equal(await evaluate("document.querySelector('#broadcast-confirmation').hidden"),true,'Changed transaction invalidates review');
  for(const code of [429,503]){failure=code;await navigate('bitcoin-mempool');assert.match(await submit('bitcoin-mempool'),code===429?/Rate Limited/:/Upstream Unavailable/);}failure=0;
  await navigate('bitcoin-transaction-broadcast');await submit('bitcoin-transaction-broadcast',inputs['bitcoin-transaction-broadcast']);
  failure=503;
  await evaluate("document.querySelector('#broadcast-reviewed').click();document.querySelector('#broadcast-send').click()");
  for(let i=0;i<100;i++){await pause(30);if(await evaluate("document.querySelector('#tool-status').textContent.includes('Submission status is uncertain')"))break;}
  assert.match(await evaluate("document.querySelector('#tool-status').textContent"),/Check the transaction ID in the explorer before retrying/);
  failure=0;
  await navigate('private-key-to-address');const before=requests.length;
  assert.match(await submit('private-key-to-address',{private_key_hex:'00'.repeat(32)}),/Invalid Private Key/);assert.equal(requests.length,before);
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
  await send('Page.navigate',{url:`${origin}/tools/brain-wallet-generator/`});
  for(let i=0;i<100;i++){await pause(30);if(await evaluate("location.pathname==='/tools/brain-wallet-generator/' && document.querySelector('h1')?.textContent.includes('Brain')"))break;}
  assert.equal(await evaluate("Boolean(document.querySelector('#tool-form,input,textarea'))"),false,'Brain wallet never collects a phrase');
  assert.match(await evaluate('document.body.textContent'),/Brain wallets are unsafe for real funds/);
  assert.deepEqual(errors,[],'No browser exceptions');assert.deepEqual(leakedRequests,[],'No unmocked API requests');
  console.log('Tools: 39 interactive pages + education contract, local WASM, wallet privacy, QR, explicit broadcast, changed-review rejection, 429/503, clear and 3 viewports verified.');
}finally{
  ws?.close();chrome.kill('SIGTERM');
  await Promise.race([new Promise(resolve=>chrome.once('exit',resolve)),pause(1000)]);
  await new Promise(resolve=>server.close(resolve));rmSync(profile,{recursive:true,force:true});
}
