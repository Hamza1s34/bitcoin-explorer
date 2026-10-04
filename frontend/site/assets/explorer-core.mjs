/** @typedef {import('./explorer-types.js').Route} Route */

export class ApiError extends Error {
  /** @param {number} status */
  constructor(status) {
    super(status === 400 ? 'Enter a valid Bitcoin mainnet address, transaction ID or block.'
      : status === 404 ? 'No result found. Historical transaction lookup may need its block hash.'
      : status === 429 ? 'Too many requests. Wait a minute before trying again.'
      : 'Data is temporarily unavailable. Please try again.');
    this.status = status;
  }
}

/** Exact BTC formatting; amounts never pass through floating point.
 * @param {string} value @param {boolean} [signed] */
export function btc(value, signed = false) {
  if (typeof value !== 'string' || !/^-?\d{1,20}$/.test(value)) throw new Error('Invalid amount');
  const sat = BigInt(value);
  const absolute = sat < 0n ? -sat : sat;
  const fraction = (absolute % 100_000_000n).toString().padStart(8, '0');
  return `${sat < 0n ? '-' : signed && sat > 0n ? '+' : ''}${absolute / 100_000_000n}.${fraction} BTC`;
}

/** @param {number} value */
export function number(value) {
  if (!Number.isSafeInteger(value) || value < 0) throw new Error('Invalid number');
  return value.toLocaleString('en-US');
}

/** Group decimal strings without losing precision; round only displayed fractional digits.
 * @param {string} value @param {number} [digits] */
export function decimal(value, digits = 2) {
  if (typeof value !== 'string' || !/^\d{1,24}(?:\.\d{1,18})?$/.test(value) || !Number.isInteger(digits) || digits < 0 || digits > 8) throw new ApiError(502);
  const [whole, fraction = ''] = value.split('.');
  const scale = 10n ** BigInt(digits);
  const rounded = BigInt(whole) * scale + BigInt((fraction + '0'.repeat(digits + 1)).slice(0, digits + 1)) / 10n
    + (Number(fraction[digits] ?? '0') >= 5 ? 1n : 0n);
  return (rounded / scale).toLocaleString('en-US') + (digits ? '.' + (rounded % scale).toString().padStart(digits, '0') : '');
}

/** @param {string} value @returns {string} */
export function compact(value) {
  decimal(value);
  const [whole, fraction = ''] = value.split('.');
  const units = ['', 'thousand', 'million', 'billion', 'trillion', 'quadrillion', 'quintillion', 'sextillion'];
  const group = Math.min(Math.floor((BigInt(whole).toString().length - 1) / 3), units.length - 1);
  if (!group) return decimal(value);
  const divisor = 10n ** BigInt(group * 3);
  const shifted = `${BigInt(whole) / divisor}.${(BigInt(whole) % divisor).toString().padStart(group * 3, '0')}${fraction}`;
  const [head, tail] = shifted.split('.');
  return `${decimal(head + '.' + tail.slice(0,3))} ${units[group]}`;
}

/** @param {number} value */
export function time(value) {
  if (!Number.isSafeInteger(value) || value <= 0 || value > 8_640_000_000_000) throw new Error('Invalid time');
  return new Date(value * 1000).toISOString().replace('T', ' ').replace('.000Z', ' UTC');
}

/** Only public identifier shapes reach the search endpoint; checksum verification stays in Rust.
 * @param {string} value */
export function searchInput(value) {
  const id = value.trim();
  if (/^\d{1,10}$/.test(id) && BigInt(id) <= 4_294_967_295n || /^[a-f\d]{64}$/i.test(id)
    || /^(?:[13][1-9A-HJ-NP-Za-km-z]{25,34}|bc1[ac-hj-np-z02-9]{8,87})$/i.test(id)) return id;
  throw new ApiError(400);
}

/** Search forms submit one public identifier; entity routes use readRoute instead.
 * @param {string} query @returns {string | null} */
export function readSearchQuery(query) {
  const params = new URLSearchParams(query);
  if (!params.has('q')) return null;
  if (params.getAll('q').length !== 1 || [...params.keys()].some(key => key !== 'q')) throw new ApiError(400);
  return searchInput(params.get('q') ?? '');
}

/** @param {URLSearchParams} params @param {string} key */
function offset(params, key) {
  const value = params.get(key) ?? '0';
  if (!/^\d{1,6}$/.test(value) || Number(value) > 100_000 || Number(value) % 25) throw new ApiError(400);
  return Number(value);
}

/** @param {string} query @returns {Route} */
export function readRoute(query) {
  const params = new URLSearchParams(query);
  const entityKeys = ['block', 'tx', 'address'].filter(key => params.has(key));
  if (entityKeys.length > 1 || [...params.keys()].some(key => !['block','tx','address','offset','input_offset','output_offset','block_hash','after'].includes(key))
    || [...params.keys()].some(key => params.getAll(key).length !== 1)) throw new ApiError(400);
  const key = entityKeys[0];
  const id = key ? searchInput(params.get(key) ?? '') : '';
  if (key === 'tx' && !/^[a-f\d]{64}$/i.test(id) || key === 'block' && !/^(?:\d{1,10}|[a-f\d]{64})$/i.test(id)
    || key === 'address' && !/^(?:[13]|bc1)/i.test(id)) throw new ApiError(400);
  const blockHash = params.get('block_hash') ?? '';
  const after = params.get('after') ?? '';
  if ([blockHash, after].some(value => value && !/^[a-f\d]{64}$/i.test(value))) throw new ApiError(400);
  if (key !== 'tx' && (blockHash || params.has('input_offset') || params.has('output_offset'))
    || key !== 'block' && params.has('offset') || key !== 'address' && after) throw new ApiError(400);
  return { kind: key === 'block' ? 'block' : key === 'tx' ? 'transaction' : key === 'address' ? 'address' : 'overview',
    id, offset: offset(params,'offset'), inputOffset: offset(params,'input_offset'), outputOffset: offset(params,'output_offset'), blockHash, after };
}

/** @param {'block'|'transaction'|'address'} kind @param {string} id @param {Record<string,string|number>} [extra] */
export function explorerUrl(kind, id, extra = {}) {
  const params = new URLSearchParams({ [kind === 'transaction' ? 'tx' : kind]: id });
  for (const [key,value] of Object.entries(extra)) if (value !== '' && value !== 0) params.set(key,String(value));
  const query = params.toString();
  readRoute(query);
  return `/bitcoin-explorer/?${query}`;
}

/** @template T @param {string} path @param {AbortSignal} signal @returns {Promise<T>} */
export async function api(path, signal) {
  const response = await fetch(`/api/v1/explorer/${path}`, { signal, cache: 'no-store', credentials: 'omit', referrerPolicy: 'no-referrer' });
  if (!response.ok) throw new ApiError(response.status);
  return response.json();
}

/** @template T @param {import('./explorer-types.js').Snapshot<T>} value */
export function snapshot(value) {
  if (!value || value.network !== 'mainnet' || !['publicnode','tatum','blockstream'].includes(value.source) || !value.data) throw new ApiError(502);
  time(value.updated_at);
  return value;
}
