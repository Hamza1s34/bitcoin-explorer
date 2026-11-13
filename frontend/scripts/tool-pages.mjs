import { readFileSync } from 'node:fs';

// One catalog defines the Rust dispatch contract and all 40 static tool forms.
const catalog = JSON.parse(readFileSync(new URL('../../backend/tools-core/catalog.json', import.meta.url), 'utf8'));
export const toolSpecs = new Map(catalog.map(tool => [tool.slug, tool]));
const escape = value => String(value).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;').replaceAll("'",'&#39;');

export function toolForm(slug) {
  const spec = toolSpecs.get(slug);
  if (!spec) throw new Error(`Missing tool contract: ${slug}`);
  const controls = spec.fields.map(([key,label,kind,value,extra]) => {
    const id = `tool-${key}`;
    const required = extra === false ? '' : ' required';
    const privacy = ' autocomplete="off" autocapitalize="none" spellcheck="false"';
    if (kind === 'hidden') return `<input type="hidden" name="${key}" value="${escape(value)}">`;
    if (kind === 'select') return `<div class="tool-field"><label for="${id}">${escape(label)}</label><select id="${id}" name="${key}"${required}>${extra.map(option => {
      const [optionValue,optionLabel] = Array.isArray(option) ? option : [option,option];
      return `<option value="${escape(optionValue)}"${optionValue === value ? ' selected' : ''}>${escape(optionLabel)}</option>`;
    }).join('')}</select></div>`;
    if (kind === 'multi-select') return `<fieldset class="tool-field tool-coins"><legend>${escape(label)}</legend><div class="tool-choice-list">${extra.map(([optionValue,optionLabel]) => `<label class="tool-choice"><input type="checkbox" name="${key}" value="${escape(optionValue)}" data-kind="multi-select"${value.includes(optionValue) ? ' checked' : ''}>${escape(optionLabel)}</label>`).join('')}</div></fieldset>`;
    if (kind === 'boolean') return `<div class="tool-field tool-check"><input type="checkbox" id="${id}" name="${key}"${value ? ' checked' : ''} data-kind="boolean"><label for="${id}">${escape(label)}</label></div>`;
    if (kind.includes('textarea') || kind === 'lines') {
      const randomSeed = slug === 'hd-wallet-derivation' && key === 'seed_hex';
      return `<div class="tool-field">${randomSeed ? '<div class="tool-seed-actions"><button class="button secondary" type="button" id="tool-random-seed">Generate random seed</button></div>' : ''}<label for="${id}">${escape(label)}</label><textarea id="${id}" name="${key}" rows="${randomSeed ? 2 : 4}" maxlength="${randomSeed ? 128 : slug === 'brain-wallet-generator' ? 1024 : 2000000}" data-kind="${kind}"${privacy}${required}>${escape(value)}</textarea></div>`;
    }
    return `<div class="tool-field"><label for="${id}">${escape(label)}</label><input id="${id}" name="${key}" type="${kind === 'secret' ? 'password' : kind === 'number' ? 'number' : 'text'}" data-kind="${kind}" value="${escape(value)}"${kind === 'number' ? ' min="0" step="1"' : ' maxlength="1024"'}${privacy}${required}></div>`;
  }).join('');
  const network = spec.execution === 'network';
  const warning = network ? 'Public mainnet data is shared with blockchain providers.' : spec.execution === 'local' ? 'Wallet secrets stay on-device. Unaudited key tools; do not use with real funds.' : 'Calculates locally. Estimates are not guarantees.';
  const broadcast = slug === 'bitcoin-transaction-broadcast';
  return `<section class="tool-panel" aria-labelledby="tool-heading"><p id="tool-privacy" class="tool-note">${warning}${spec.note ? ` ${escape(spec.note)}` : ''}</p>
<form id="tool-form" data-tool="${slug}" data-execution="${spec.execution}" autocomplete="off" aria-describedby="tool-privacy"><fieldset disabled>${controls}<div class="actions"><button class="button" type="submit">${broadcast ? 'Review signed transaction' : network ? 'Look up' : 'Calculate'}</button><button class="button secondary" type="reset">Clear inputs & result</button></div></fieldset></form>
<p id="tool-status" role="status" aria-live="polite">Enable JavaScript to use this tool.</p><noscript><p>JavaScript is required. The tool description and navigation remain available.</p></noscript>
<div id="tool-results" aria-busy="false"></div>${broadcast ? '<div id="broadcast-confirmation" hidden><label><input type="checkbox" id="broadcast-reviewed"> I reviewed the mainnet destination outputs and fee shown above.</label><button class="button" id="broadcast-send" type="button" disabled>Confirm & broadcast to mainnet</button></div>' : ''}
<div id="tool-export" hidden><p id="tool-export-note" class="tool-note"></p><div class="actions"><button class="button secondary" type="button" id="tool-download" aria-describedby="tool-export-note">Download result JSON</button></div></div>
</section>`;
}
