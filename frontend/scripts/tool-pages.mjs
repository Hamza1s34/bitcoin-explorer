import { readFileSync } from 'node:fs';

// One catalog defines the Rust dispatch contract and all 40 static tool forms.
const catalog = JSON.parse(readFileSync(new URL('../../backend/tools-core/catalog.json', import.meta.url), 'utf8'));
export const toolSpecs = new Map(catalog.map(tool => [tool.slug, tool]));
const escape = value => String(value).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;').replaceAll("'",'&#39;');

export function toolForm(slug) {
  const spec = toolSpecs.get(slug);
  if (!spec) throw new Error(`Missing tool contract: ${slug}`);
  if (spec.execution === 'education') return `<section class="content-section"><h2>Safer backups</h2><p>${escape(spec.note)}</p><a class="button" href="/tools/bip39-seed-phrase-generator/">Open the secure mnemonic generator</a></section>`;
  const controls = spec.fields.map(([key,label,kind,value,extra]) => {
    const id = `tool-${key}`;
    const required = extra === false ? '' : ' required';
    const privacy = ' autocomplete="off" autocapitalize="none" spellcheck="false"';
    if (kind === 'hidden') return `<input type="hidden" name="${key}" value="${escape(value)}">`;
    if (kind === 'select') return `<div class="tool-field"><label for="${id}">${escape(label)}</label><select id="${id}" name="${key}"${required}>${extra.map(option => `<option value="${escape(option)}"${option === value ? ' selected' : ''}>${escape(option)}</option>`).join('')}</select></div>`;
    if (kind === 'boolean') return `<div class="tool-field tool-check"><input type="checkbox" id="${id}" name="${key}"${value ? ' checked' : ''} data-kind="boolean"><label for="${id}">${escape(label)}</label></div>`;
    if (kind.includes('textarea') || kind === 'lines') return `<div class="tool-field"><label for="${id}">${escape(label)}</label><textarea id="${id}" name="${key}" rows="4" maxlength="2000000" data-kind="${kind}"${privacy}${required}>${escape(value)}</textarea></div>`;
    return `<div class="tool-field"><label for="${id}">${escape(label)}</label><input id="${id}" name="${key}" type="${kind === 'secret' ? 'password' : kind === 'number' ? 'number' : 'text'}" data-kind="${kind}" value="${escape(value)}"${kind === 'number' ? ' min="0" step="1"' : ' maxlength="1024"'}${privacy}${required}></div>`;
  }).join('');
  const network = spec.execution === 'network';
  const warning = network ? 'Public lookups are shared with blockchain providers. Check the network and review transaction details before broadcasting.' : spec.execution === 'local' ? 'Runs on your device. No wallet secrets are sent to the server. These key tools have not received an independent audit; do not use with real funds.' : 'Calculates on your device. Results that depend on future blocks or policy are estimates.';
  const broadcast = slug === 'bitcoin-transaction-broadcast';
  return `<section class="content-section tool-panel" aria-labelledby="tool-heading"><h2 id="tool-heading">Use this tool</h2><p id="tool-privacy">${warning}</p>${spec.note ? `<p class="fine-print">${escape(spec.note)}</p>` : ''}
<form id="tool-form" data-tool="${slug}" data-execution="${spec.execution}" autocomplete="off" aria-describedby="tool-privacy"><fieldset disabled>${controls}<div class="actions"><button class="button" type="submit">${broadcast ? 'Review signed transaction' : network ? 'Look up' : 'Calculate'}</button><button class="button secondary" type="reset">Clear inputs & result</button></div></fieldset></form>
<p id="tool-status" role="status" aria-live="polite">Enable JavaScript to use this tool.</p><noscript><p>JavaScript is required. The tool description and navigation remain available.</p></noscript>
<div id="tool-results" aria-busy="false"></div>${broadcast ? '<div id="broadcast-confirmation" hidden><label><input type="checkbox" id="broadcast-reviewed"> I reviewed the mainnet destination outputs and fee shown above.</label><button class="button" id="broadcast-send" type="button" disabled>Confirm & broadcast to mainnet</button></div>' : ''}
</section>`;
}
