// Browser checks start a local Node/Vite server and use bounded API fixtures.
// No Docker or backend is needed: npm --prefix frontend run test:browser
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

const configuredOrigin = process.argv[2] ?? process.env.EXPLORER_TEST_ORIGIN;
const server = configuredOrigin ? null : await createServer({
  root: fileURLToPath(new URL('../',import.meta.url)),
  server: {host:'127.0.0.1',port:0,strictPort:false},
});
await server?.listen();
const origin = configuredOrigin ?? server.resolvedUrls.local[0].replace(/\/$/,'');
const profile = mkdtempSync(join(tmpdir(),'qbitcoin-explorer-browser-'));
const chrome = spawn(process.env.CHROME_BIN ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', [
  '--headless=new','--disable-gpu','--no-first-run','--no-default-browser-check','--disable-background-networking',
  '--remote-debugging-port=0','--user-data-dir='+profile,'about:blank',
],{stdio:'ignore'});
const pause = ms => new Promise(resolve => setTimeout(resolve,ms));
const hash = 'ab'.repeat(32), txid = 'cd'.repeat(32), address = '1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa';
const snap = data => ({network:'mainnet',source:'publicnode',updated_at:1700000000,data});
const overview = {chain:snap({height:100,best_block_hash:hash,difficulty:150000000000000}),mempool:snap({transactions:123,vbytes:23456}),
  fees:[2,6,12].map(target=>snap({requested_blocks:target,estimated_blocks:target,sat_vb:1.5})),
  blocks:Array.from({length:10},(_,i)=>snap({height:100-i,hash:i ? i.toString(16).padStart(64,'0') : hash,time:1700000000-i*600,transactions:100+i})),
  recent_transactions:snap({block_hash:hash,height:100,txids:Array.from({length:10},(_,i)=>i ? i.toString(16).padStart(64,'0') : txid)}),
  adjustment:snap({next_height:2016,blocks_remaining:1916,estimated_change_percent:2.34,estimated_remaining_seconds:1149600}),warnings:[]};
const marketSnap = (source,data) => ({currency:'USD',source,updated_at:1700000000,data});
const market = {quote:marketSnap('coinmarketcap',{price_usd:'85328.85',market_cap_usd:'1704089750592.40',circulating_supply:'19970852.00',volume_24h_usd:'14530083566.8489',change_24h_percent:0.53}),
  chart:marketSnap('kraken',Array.from({length:25},(_,i)=>({time:1700000000-(24-i)*3600,price_usd:(85100+Math.sin(i*.7)*170+i*8).toFixed(2)}))),warnings:[]};
const block = snap({header:{hash,height:100,confirmations:4,time:1700000000,difficulty:123,merkleroot:hash,previousblockhash:txid,nextblockhash:null},
  size:500,weight:2000,transaction_count:50,txids:Array.from({length:25},(_,i)=>i.toString(16).padStart(64,'0')),offset:0,next_offset:25});
const transaction = snap({txid,block_hash:hash,confirmations:4,block_time:1700000000,size:100,vsize:100,weight:400,coinbase:false,signals_rbf:true,total_output_sat:'9007199254740993',
  inputs:[{txid:hash,vout:1,sequence:4294967293}],outputs:[{index:0,address,kind:'p2pkh',value_sat:'1'},
    {index:1,address:null,kind:'op_return',value_sat:'0',op_return:{script_hex:'6a0548656c6c6f',script_bytes:7,data_hex:'48656c6c6f',data_bytes:5,push_count:1,text:'Hello Bitcoin 🟠 سلام',truncated:false,decode_error:null}},
    {index:2,address:null,kind:'op_return',value_sat:'0',op_return:{script_hex:'6a02fffe',script_bytes:4,data_hex:'fffe',data_bytes:2,push_count:1,text:null,truncated:false,decode_error:null}}],
  input_count:26,output_count:26,input_offset:0,output_offset:0,next_input_offset:25,next_output_offset:25});
const summary = {...snap({address,address_type:'p2pkh',confirmed_balance_sat:'123456789',unconfirmed_delta_sat:'-1',total_received_sat:'9007199254740993',total_sent_sat:'0',confirmed_transactions:26,unconfirmed_transactions:1,confirmed_utxos:1}),source:'blockstream'};
const history = {...snap({address,transactions:[{txid,block_hash:hash,block_height:100,block_time:1700000000,fee_sat:'100',vsize:100,value_change_sat:'-1'}],next_cursor:txid}),source:'blockstream'};
let ws, failure = 0, historyFailure = false, badText = false, marketFailure = false, chartFailure = false, coinloreFallback = false;
const runtimeErrors = [], requests = [];
let holdResponses = false;
const heldResponses = [];
try {
  const {readFileSync,existsSync} = await import('node:fs');
  let port;
  for(let attempt=0;attempt<100;attempt++) {
    if(existsSync(join(profile,'DevToolsActivePort'))) {port = Number(readFileSync(join(profile,'DevToolsActivePort'),'utf8').split('\n')[0]);break;}
    await pause(100);
  }
  assert.ok(port,'Chrome debugger started');
  const target = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`,{method:'PUT'})).json();
  ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve,reject)=>{ws.onopen=resolve;ws.onerror=reject;});
  const pending = new Map(); let sequence=0;
  const send = (method,params={}) => new Promise((resolve,reject)=>{
    const id=++sequence;
    const timer=setTimeout(()=>{pending.delete(id);reject(new Error(method+' timed out'));},45000);
    pending.set(id,{resolve,reject,timer});ws.send(JSON.stringify({id,method,params}));
  });
  ws.onmessage = event => {
    const message = JSON.parse(event.data);
    if(message.id && pending.has(message.id)) {
      const value=pending.get(message.id);pending.delete(message.id);clearTimeout(value.timer);
      message.error ? value.reject(message.error) : value.resolve(message.result);
    }
    if(message.method==='Runtime.exceptionThrown') runtimeErrors.push(message.params.exceptionDetails.text);
    if(message.method==='Fetch.requestPaused') {
      const {requestId,request} = message.params;
      const url=new URL(request.url);requests.push(url.pathname+url.search);
      let data=overview,status=failure || 200;
      if(url.pathname.endsWith('/market')) { data = chartFailure ? {...market,chart:null,warnings:['chart_unavailable']} : market; if(marketFailure) status=503; if(coinloreFallback) data={...market,quote:{...market.quote,source:'coinlore'}}; }
      else if(url.pathname.endsWith('/search')) {
        const id=url.searchParams.get('q');
        data={kind:id===address?'address':id===txid?'transaction':'block',id};
      }
      else if(url.pathname.includes('/blocks/')) {
        const offset=Number(url.searchParams.get('offset') ?? 0);
        data={...block,data:{...block.data,offset,next_offset:offset ? null:25}};
      } else if(url.pathname.includes('/transactions/') && !url.pathname.includes('/addresses/')) {
        data=structuredClone(transaction);
        data.data.input_offset=Number(url.searchParams.get('input_offset')??0);
        data.data.output_offset=Number(url.searchParams.get('output_offset')??0);
        if(badText) { data.data.outputs[0]={index:0,address:null,kind:'<img src=x onerror="window.injected=true">',value_sat:'1'}; data.data.outputs[1].op_return.text='<img src=x onerror="window.injected=true">'; }
      } else if(url.pathname.includes('/addresses/') && url.pathname.endsWith('/transactions')) {
        data=history;
        if(historyFailure) status=503;
        if(url.searchParams.has('after')) data={...history,data:{...history.data,next_cursor:null}};
      } else if(url.pathname.includes('/addresses/')) data=summary;
      const fulfill = () => send('Fetch.fulfillRequest',{requestId,responseCode:status,responseHeaders:[{name:'Content-Type',value:'application/json'}],
        body:Buffer.from(JSON.stringify(status===200?data:{status:'upstream_unavailable'})).toString('base64')});
      if (holdResponses) heldResponses.push(fulfill);
      else void fulfill();
    }
  };
  await send('Page.enable');await send('Runtime.enable');
  await send('Fetch.enable',{patterns:[{urlPattern:'*/api/v1/explorer/*'}]});
  const evaluate = async expression => {
    const result = await send('Runtime.evaluate',{expression,awaitPromise:true,returnByValue:true});
    if(result.exceptionDetails) throw new Error('Browser evaluation failed: '+result.exceptionDetails.text);
    return result.result.value;
  };
  async function publicPage(path) {
    await send('Page.navigate',{url:origin+path});
    for (let attempt=0;attempt<100;attempt++) {
      await pause(50);
      if (await evaluate(`location.pathname===${JSON.stringify(path)} && document.readyState==='complete' && Boolean(document.querySelector('footer'))`)) break;
    }
    await evaluate('document.fonts.ready');
  }
  for (const width of [1440,768,390,320]) {
    await send('Emulation.setDeviceMetricsOverride',{width,height:1000,deviceScaleFactor:1,mobile:width<500});
    for (const path of ['/','/bitcoin-wallet/','/products/','/features/','/about/','/privacy-policy/','/terms/','/contact/','/features/blockchain-search/','/features/local-wallet-creation/','/features/transaction-inspection/','/features/payment-requests/','/features/bitcoin-conversions/']) {
      await publicPage(path);
      assert.equal(await evaluate('document.documentElement.scrollWidth>innerWidth'),false,path+' at '+width);
      if (path === '/' && [1440,390].includes(width)) {
        await evaluate('Promise.allSettled(document.getAnimations().map(animation=>animation.finished))');
        const capture=await send('Page.captureScreenshot',{format:'png'});
        writeFileSync(join(tmpdir(),`qbitcoin-home-${width}.png`),Buffer.from(capture.data,'base64'));
      }
    }
  }
  await send('Emulation.setDeviceMetricsOverride',{width:1440,height:600,deviceScaleFactor:1,mobile:false});
  await publicPage('/');
  assert.equal(await evaluate("getComputedStyle(document.documentElement).scrollBehavior"),'smooth');
  assert.match(await evaluate("getComputedStyle(document.querySelector('.hero'),'::before').backgroundImage"),/linear-gradient.*radial-gradient/,'Hero has a CSS grid and gradient');
  await evaluate(`(()=>{const section=document.querySelector('.section-head');window.revealCount=0;const animate=section.animate.bind(section);section.animate=(...args)=>{window.revealCount++;return animate(...args)};section.scrollIntoView({behavior:'instant'});})()`);
  await pause(150);
  assert.equal(await evaluate('window.revealCount'),1,'Scroll reveals a section once');
  await evaluate("scrollTo({top:0,behavior:'instant'})");
  await pause(100);
  await evaluate("document.querySelector('.section-head').scrollIntoView({behavior:'instant'})");
  await pause(100);
  assert.equal(await evaluate('window.revealCount'),1,'Repeated scrolling does not restart the animation');
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
  await pause(50);
  assert.equal(await evaluate("getComputedStyle(document.documentElement).scrollBehavior"),'auto');
  assert.equal(await evaluate("document.querySelector('.section-head').getAnimations().length"),0,'Preference changes cancel ongoing reveals');
  await publicPage('/');
  assert.equal(await evaluate('document.getAnimations().length'),0,'Reduced motion skips entry animations');
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'no-preference'}]});
  await send('Emulation.setScriptExecutionDisabled',{value:true});
  await publicPage('/');
  await pause(600);
  assert.equal(await evaluate("getComputedStyle(document.querySelector('.product-card')).opacity"),'1','Content remains visible without JavaScript');
  assert.equal(await evaluate("document.querySelectorAll('.tool-link').length"),41);
  await send('Emulation.setScriptExecutionDisabled',{value:false});
  await publicPage('/');
  let count=requests.length;
  await evaluate(`document.querySelector('#explorer-query').value='seed phrase must stay private';document.querySelector('#explorer-search').requestSubmit()`);
  await pause(100);
  assert.equal(requests.length,count,'Invalid homepage search makes no API request');
  assert.equal(await evaluate('location.pathname'),'/','Invalid homepage search does not navigate');
  assert.equal(await evaluate("document.querySelector('#explorer-query').validity.customError"),true);
  await evaluate(`document.querySelector('#explorer-query').value='100';document.querySelector('#explorer-query').dispatchEvent(new Event('input'));document.querySelector('#explorer-query').focus()`);
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'Enter',code:'Enter',windowsVirtualKeyCode:13,text:'\r',unmodifiedText:'\r'});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'Enter',code:'Enter',windowsVirtualKeyCode:13});
  for (let attempt=0;attempt<100;attempt++) {
    await pause(50);
    if (await evaluate("location.pathname==='/bitcoin-explorer/' && location.search==='?block=100' && document.querySelector('#explorer-results')?.getAttribute('aria-busy')==='false' && document.querySelector('#explorer-results')?.textContent.includes('Block 100')")) break;
  }
  assert.equal(await evaluate('location.search'),'?block=100','Enter from homepage opens the resolved block');
  assert.match(await evaluate("document.querySelector('#explorer-results').textContent"),/Block 100/);
  assert.equal(requests.slice(count).filter(path=>path.includes('/search?q=100')).length,1,'Homepage query resolves once');
  assert.equal(requests.slice(count).filter(path=>path.endsWith('/overview') || path.endsWith('/market')).length,0,'Resolved detail does not fetch the overview');
  async function waitExplorer(search) {
    for(let attempt=0;attempt<700;attempt++) {
      await pause(50);
      if(await evaluate(`location.pathname==='/bitcoin-explorer/' && location.search===${JSON.stringify(search)} && document.readyState==='complete' && document.querySelector('#explorer-results')?.getAttribute('aria-busy')==='false' && document.querySelector('#explorer-dashboard')?.getAttribute('aria-busy')==='false' && document.querySelector('#explorer-results')?.children.length+document.querySelector('#explorer-dashboard')?.children.length>0`)) return;
    }
    throw new Error('Explorer did not finish: '+search);
  }
  async function navigate(path) {
    await send('Page.navigate',{url:origin+path});
    await waitExplorer(new URL(path,origin).search);
    await evaluate('document.fonts.ready');
    assert.equal(await evaluate("document.querySelectorAll('.skeleton-panel').length"),0,'Finished loads remove all skeletons: '+path);
    return evaluate(`({text:document.querySelector('#explorer-results').innerText+' '+document.querySelector('#explorer-dashboard').innerText,links:[...document.querySelectorAll('#explorer-results a')].map(a=>({text:a.textContent,href:a.getAttribute('href')})),overflow:document.documentElement.scrollWidth>innerWidth,robots:document.querySelector('meta[name="robots"]').content})`);
  }
  holdResponses=true;
  await publicPage('/bitcoin-explorer/');
  for (let attempt=0;attempt<100 && heldResponses.length<2;attempt++) await pause(50);
  assert.equal(heldResponses.length,2,'Dashboard requests are pending');
  assert.equal(await evaluate("document.querySelector('#explorer-results').getAttribute('aria-busy')"),'true');
  assert.ok(await evaluate("document.querySelectorAll('.skeleton-panel').length>0"),'Skeletons are visible while data loads');
  holdResponses=false;
  await Promise.all(heldResponses.splice(0).map(fulfill=>fulfill()));
  await evaluate(`(async()=>{while(document.querySelector('#explorer-results').getAttribute('aria-busy')==='true')await new Promise(r=>setTimeout(r,20));})()`);
  assert.equal(await evaluate("document.querySelectorAll('.skeleton-panel').length"),0,'Loaded data removes skeletons');
  assert.equal(await evaluate("document.querySelector('#explorer-results').children.length"),0,'Overview leaves no result placeholder under search');
  for (const query of ['?q=words+stay+private','?q=1&q=2','?q=1&tx='+txid]) {
    count=requests.length;
    const invalid=await navigate('/bitcoin-explorer/'+query);
    assert.match(invalid.text,/valid Bitcoin mainnet/);
    assert.equal(invalid.robots,'noindex, follow');
    assert.equal(requests.length,count,'Invalid query never reaches API');
  }
  for (const code of [404,429,503]) {
    failure=code;
    const failed=await navigate('/bitcoin-explorer/?q=100');
    assert.match(failed.text,code===404?/No result found/:code===429?/Wait a minute/:/temporarily unavailable/);
    assert.equal(failed.robots,'noindex, follow');
  }
  failure=0;
  for(const width of [1440,768,390,320]) {
    await send('Emulation.setDeviceMetricsOverride',{width,height:1000,deviceScaleFactor:1,mobile:width<500});
    for(const path of ['/bitcoin-explorer/','/bitcoin-explorer/?block=100','/bitcoin-explorer/?tx='+txid,'/bitcoin-explorer/?address='+address]) {
      count=requests.length;
      const result=await navigate(path);assert.equal(result.overflow,false,path+' at '+width);
      assert.match(result.text,path.includes('block=')?/Block 100/:path.includes('tx=')?/Transaction ID/:path.includes('address=')?/Public address/:/Recent blocks/);
      assert.ok(await evaluate("document.querySelector('#explorer-results > :first-child, #explorer-dashboard > :first-child').getBoundingClientRect().top-document.querySelector('#explorer-search').getBoundingClientRect().bottom>=24"),'Search has space above the information boxes');
      if(path.includes('?')) {
        assert.equal(await evaluate("document.querySelector('#explorer-dashboard').children.length"),0,'Detail pages show no overview');
        assert.equal(requests.slice(count).filter(path=>path.endsWith('/overview') || path.endsWith('/market')).length,0,'Detail pages fetch only their entity');
      }
      assert.equal(result.robots,path.includes('?')?'noindex, follow':'index, follow');
      if(path.includes('tx=')) { assert.match(result.text,/90071992\.54740993 BTC/); assert.match(result.text,/Hello Bitcoin 🟠 سلام/); assert.match(result.text,/Binary or non-text data/); }
      if(path.includes('address=')) assert.match(result.text,/-0\.00000001 BTC/);
      if(width===1440 || width===390) {
        const capture=await send('Page.captureScreenshot',{format:'png'});
        writeFileSync(join(tmpdir(),`qbitcoin-explorer-${path.includes('address=')?'address':path.includes('tx=')?'tx':path.includes('block=')?'block':'overview'}-${width}.png`),Buffer.from(capture.data,'base64'));
      }
    }
  }

  await navigate('/bitcoin-explorer/');
  const dashboard = await evaluate(`({text:document.querySelector('#explorer-dashboard').innerText,blocks:document.querySelectorAll('#recent-blocks tbody tr').length,txs:document.querySelectorAll('#recent-transactions tbody tr').length,chart:document.querySelector('svg.price-chart polyline')?.getAttribute('stroke'),hero:!!document.querySelector('.page-hero')})`);
  assert.equal(dashboard.blocks,10); assert.equal(dashboard.txs,10); assert.equal(dashboard.chart,'#f7931a'); assert.equal(dashboard.hero,false);
  for (const value of ['85,328.85','1,704,089,750,592.40','1.70 trillion','19,970,852.00000000','150,000,000,000,000.00','150.00 trillion','10.0 min','2.34% estimated']) assert.ok(dashboard.text.includes(value),value);
  count=requests.length;
  const transactionSearch=await evaluate("new URL(document.querySelector('#recent-transactions tbody a').href).search");
  await evaluate(`window.overviewDocument=true;document.querySelector('#recent-transactions tbody a').click()`);
  await waitExplorer(transactionSearch);
  assert.match(await evaluate(`document.querySelector('#explorer-results').innerText`),/Hello Bitcoin/);
  assert.equal(requests.slice(count).filter(path=>path.endsWith('/overview') || path.endsWith('/market')).length,0,'Transaction links do not fetch the overview');
  assert.equal(await evaluate('typeof window.overviewDocument'),'undefined','Transaction links open a new document');
  assert.equal(await evaluate("document.querySelector('#explorer-dashboard').children.length"),0);
  await evaluate('history.back()'); await waitExplorer('');
  assert.equal(await evaluate('location.search'),'');
  assert.equal(await evaluate(`document.querySelector('#explorer-results').children.length`),0);
  const blockSearch=await evaluate("new URL(document.querySelector('#recent-blocks tbody a').href).search");
  await evaluate(`window.overviewDocument=true;document.querySelector('#recent-blocks tbody a').click()`);
  await waitExplorer(blockSearch);
  assert.match(await evaluate(`document.querySelector('#explorer-results').innerText`),/Block 100/);
  assert.equal(await evaluate('typeof window.overviewDocument'),'undefined','Block links open a new document');
  assert.equal(await evaluate("document.querySelector('#explorer-dashboard').children.length"),0);
  marketFailure=true;
  let partial=await navigate('/bitcoin-explorer/'); assert.match(partial.text,/Price unavailable/); assert.match(partial.text,/Recent blocks/);
  marketFailure=false; chartFailure=true;
  partial=await navigate('/bitcoin-explorer/'); assert.match(partial.text,/24-hour chart unavailable/); assert.match(partial.text,/85,328.85/); chartFailure=false;
  coinloreFallback=true; partial=await navigate('/bitcoin-explorer/'); assert.match(partial.text,/CoinLore \(fallback\)/); assert.match(partial.text,/85,328.85/); coinloreFallback=false;
  let result=await navigate('/bitcoin-explorer/?block=100&offset=25');
  assert.ok(result.links.some(link=>link.text==='Previous 25'));assert.ok(!result.links.some(link=>link.text==='Next 25'));
  result=await navigate('/bitcoin-explorer/?tx='+txid+'&input_offset=25&output_offset=25');
  assert.equal(result.links.filter(link=>link.text==='Previous 25').length,2);
  result=await navigate('/bitcoin-explorer/?address='+address+'&after='+txid);
  assert.ok(result.links.some(link=>link.text==='Newest transactions'));assert.ok(!result.links.some(link=>link.text==='Older transactions'));
  historyFailure=true;result=await navigate('/bitcoin-explorer/?address='+address);
  assert.match(result.text,/1\.23456789 BTC/);assert.match(result.text,/History unavailable/);historyFailure=false;
  for(const status of [404,429,503]) {
    failure=status;result=await navigate('/bitcoin-explorer/');assert.match(result.text,/Unable to load data/);
    assert.match(result.text,status===404?/No result found/:status===429?/Wait a minute/:/temporarily unavailable/);
  }
  failure=0;badText=true;await navigate('/bitcoin-explorer/?tx='+txid);
  assert.equal(await evaluate("Boolean(window.injected || document.querySelector('#explorer-results img'))"),false);badText=false;
  await navigate('/bitcoin-explorer/');count=requests.length;
  await evaluate(`document.querySelector('#explorer-query').value='seed phrase must stay private';document.querySelector('#explorer-search').requestSubmit()`);
  await pause(100);assert.equal(requests.length,count,'Invalid search never reaches API');
  assert.match(await evaluate("document.querySelector('#explorer-results').textContent"),/valid Bitcoin mainnet/);
  for(const [query,search] of [['100','?block=100'],[txid,'?tx='+txid],[address,'?address='+address]]) {
    count=requests.length;
    await evaluate(`document.querySelector('#explorer-query').value=${JSON.stringify(query)};document.querySelector('#explorer-search').requestSubmit()`);
    await waitExplorer(search);
    assert.ok(requests.slice(count).some(path=>path.includes('/search?q='+query)));
    assert.equal(await evaluate("document.querySelector('#explorer-dashboard').children.length"),0,'Search opens a detail page without overview boxes');
    assert.equal(requests.slice(count).filter(path=>path.endsWith('/overview') || path.endsWith('/market')).length,0);
    assert.equal(await evaluate("document.querySelectorAll('.skeleton-panel').length"),0);
  }
  if(process.env.EXPLORER_TEST_LIVE==='1') {
    await send('Fetch.disable');
    for(const path of ['/bitcoin-explorer/','/bitcoin-explorer/?block=969864','/bitcoin-explorer/?tx=04453bd51515e7014016d1ea328ee1f731185688e60e274a5058b6e72472ed7d','/bitcoin-explorer/?address='+address]) {
      let data=await navigate(path);
      if(data.text.includes('Too many requests')) {
        console.log('Provider or API rate limit reached; waiting 60 seconds before one retry.');
        await pause(60_000);
        data=await navigate(path);
      }
      assert.match(data.text,path.includes('block=')?/Block 969,864/:path.includes('tx=')?/Transaction ID/:path.includes('address=')?/Public address/:/Recent blocks/,path);
      assert.equal(data.overflow,false,'Live view fits mobile');
      assert.doesNotMatch(data.text,/Unable to load data|History unavailable/);
      console.log('Live browser flow verified: '+path);
    }
  }
  assert.deepEqual(runtimeErrors,[],'No browser exceptions');
  assert.equal((await fetch(origin+'/bitcoin-explorer/?block=100')).headers.get('X-Robots-Tag'),'noindex, follow');
  assert.equal((await fetch(origin+'/app/')).status,404,'Removed app route is not served');
  console.log('Homepage, policies and feature guides: 4 viewports, grid, smooth scrolling, one-time reveals, reduced motion, no-JS content and Enter search verified. Explorer: skeleton cleanup, search spacing, separate detail pages without overview requests, price/chart, decimal stats, 10 recent blocks/transactions, OP_RETURN UTF-8/binary/XSS, pagination, partial feeds/history, 404/429/503 and noindex verified.');
} finally {
  ws?.close(); chrome.kill('SIGTERM');
  await Promise.race([new Promise(resolve=>chrome.once('exit',resolve)),pause(1000)]);
  rmSync(profile,{recursive:true,force:true});
  await server?.close();
}
