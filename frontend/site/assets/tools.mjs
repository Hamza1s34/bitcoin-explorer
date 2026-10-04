const form = document.querySelector('#tool-form');
if (form) {
  const status = document.querySelector('#tool-status');
  const results = document.querySelector('#tool-results');
  const confirmation = document.querySelector('#broadcast-confirmation');
  const reviewed = document.querySelector('#broadcast-reviewed');
  const send = document.querySelector('#broadcast-send');
  const fieldset = form.querySelector('fieldset');
  let worker, controller, revision = 0, review = null;
  fieldset.disabled = false;
  status.textContent = form.dataset.execution === 'network' ? 'Ready. Requests use public blockchain data only.' : 'Ready. Calculation runs locally.';

  function stop() {
    revision++;
    worker?.terminate(); worker = null;
    controller?.abort(); controller = null;
    results.setAttribute('aria-busy','false');
    form.querySelector('button[type="submit"]').disabled = false;
  }
  function invalidateReview() {
    review = null;
    if (confirmation) { confirmation.hidden = true; reviewed.checked = false; send.disabled = true; }
  }
  function input() {
    const value = {};
    for (const element of form.elements) {
      if (!element.name) continue;
      if (element.dataset.kind === 'boolean') value[element.name] = element.checked;
      else if (element.dataset.kind === 'number') {
        const number = Number(element.value);
        if (!Number.isSafeInteger(number) || number < 0) throw new Error('Use a nonnegative whole number.');
        value[element.name] = number;
      } else if (element.dataset.kind === 'lines') value[element.name] = element.value.split(/\r?\n/).map(v => v.trim()).filter(Boolean);
      else if (element.value !== '' || element.required) value[element.name] = element.value;
    }
    return value;
  }
  function label(key) { return key.replaceAll('_',' ').replace(/\b\w/g, c => c.toUpperCase()); }
  function display(value, parent = results) {
    if (Array.isArray(value)) {
      const list = document.createElement('ol');
      for (const item of value) { const row = document.createElement('li'); display(item,row); list.append(row); }
      parent.append(list);
    } else if (value && typeof value === 'object') {
      const list = document.createElement('dl'); list.className = 'tool-result';
      for (const [key, item] of Object.entries(value)) {
        if (key === 'rows' || key === 'quiet_zone_modules' || key === 'width') continue;
        const title = document.createElement('dt'); title.textContent = label(key);
        const detail = document.createElement('dd');
        if (item && typeof item === 'object') display(item,detail);
        else detail.textContent = item === null ? 'Unavailable' : String(item);
        list.append(title,detail);
      }
      parent.append(list);
      if (Array.isArray(value.rows)) drawQr(value,parent);
    } else { const text = document.createElement('p'); text.textContent = String(value); parent.append(text); }
  }
  function drawQr(value, parent) {
    const canvas = document.createElement('canvas');
    const quiet = 4, scale = 6, width = value.rows.length;
    canvas.width = canvas.height = (width + quiet * 2) * scale;
    canvas.className = 'payment-qr'; canvas.setAttribute('role','img');
    canvas.setAttribute('aria-label','QR code for the payment URI shown above');
    const context = canvas.getContext('2d'); context.fillStyle = '#ffffff'; context.fillRect(0,0,canvas.width,canvas.height); context.fillStyle = '#000000';
    value.rows.forEach((row,y) => [...row].forEach((bit,x) => { if (bit === '1') context.fillRect((x+quiet)*scale,(y+quiet)*scale,scale,scale); }));
    parent.append(canvas);
  }
  async function remote(value) {
    const requestController = new AbortController();
    controller = requestController;
    const timeout = setTimeout(() => requestController.abort(),30000);
    try {
      const response = await fetch(`/api/v1/tools/${form.dataset.tool}`, { method:'POST', headers:{'content-type':'application/json'}, body:JSON.stringify(value), signal:requestController.signal, cache:'no-store', credentials:'omit' });
      const result = await response.json();
      if (!response.ok) throw new Error(/^[a-z_]+$/.test(result.status) ? label(result.status) : 'Lookup unavailable. Try again later.');
      return result;
    } finally { clearTimeout(timeout); }
  }
  function local(value) {
    return new Promise((resolve,reject) => {
      worker = new Worker('/assets/tool-worker.mjs',{type:'module'});
      worker.onmessage = ({data}) => { worker?.terminate(); worker = null; data.error ? reject(new Error(label(data.error))) : resolve(data.result); };
      worker.onerror = () => { worker?.terminate(); worker = null; reject(new Error('Local tools could not load. Please reload the page.')); };
      worker.postMessage({tool:form.dataset.tool,execution:form.dataset.execution,input:value});
    });
  }
  function clear() {
    stop(); invalidateReview(); results.replaceChildren();
    for (const element of form.elements) if (element.matches?.('input,textarea') && element.type !== 'hidden') {
      if (element.type === 'checkbox') element.checked = false; else element.value = '';
    }
    status.textContent = 'Inputs and result cleared.';
  }
  form.addEventListener('input',() => { stop(); invalidateReview(); results.replaceChildren(); status.textContent = 'Input changed. Run the tool again.'; });
  form.addEventListener('reset',event => { event.preventDefault(); clear(); });
  form.addEventListener('submit',async event => {
    event.preventDefault(); stop(); invalidateReview(); results.replaceChildren();
    const requestRevision = revision;
    try {
      const value = input();
      results.setAttribute('aria-busy','true'); form.querySelector('button[type="submit"]').disabled = true; status.textContent = 'Working…';
      const result = form.dataset.execution === 'network' ? await remote(value) : await local(value);
      if (requestRevision !== revision) return;
      display(result); status.textContent = result.confirmation_required ? 'Review all outputs and the fee before confirming.' : 'Complete.';
      if (result.confirmation_required && confirmation) { review = {input:value,txid:result.txid,fee:result.fee_sat}; confirmation.hidden = false; }
    } catch (error) {
      if (requestRevision === revision) status.textContent = error.name === 'AbortError' ? 'Request timed out. Try again.' : error.message;
    } finally { if (requestRevision === revision) { results.setAttribute('aria-busy','false'); form.querySelector('button[type="submit"]').disabled = false; } }
  });
  reviewed?.addEventListener('change',() => { send.disabled = !review || !reviewed.checked; });
  send?.addEventListener('click',async () => {
    if (!review || !reviewed.checked) return;
    const requestRevision = revision;
    const payload = {...review.input,confirmed:true,reviewed_txid:review.txid,reviewed_fee_sat:review.fee};
    invalidateReview(); send.disabled = true; status.textContent = 'Submitting the reviewed transaction…';
    try { const result = await remote(payload); if (requestRevision === revision) { results.replaceChildren(); display(result); status.textContent = 'Transaction submitted.'; } }
    catch (error) { if (requestRevision === revision) status.textContent = `${error.name === 'AbortError' ? 'Broadcast response timed out.' : error.message} Submission status is uncertain. Check the transaction ID in the explorer before retrying.`; }
  });
  window.addEventListener('pagehide',clear);
}
