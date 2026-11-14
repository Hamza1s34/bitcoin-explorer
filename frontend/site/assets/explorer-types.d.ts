export type Source = 'publicnode' | 'tatum' | 'blockstream';
export interface Snapshot<T> { network: 'mainnet'; source: Source; updated_at: number; data: T }
export interface Overview {
  chain: Snapshot<{ height: number; best_block_hash: string; difficulty: number }>;
  mempool: Snapshot<{ transactions: number; vbytes: number }> | null;
  fees: Snapshot<{ requested_blocks: number; estimated_blocks: number; sat_vb: number | null }>[];
  blocks: Snapshot<{ hash: string; height: number; time: number; transactions: number }>[];
  recent_transactions: Snapshot<{block_hash: string; height: number; txids: string[]}> | null;
  adjustment: Snapshot<{next_height: number; blocks_remaining: number; estimated_change_percent: number | null; estimated_remaining_seconds: number | null}> | null;
  warnings: string[];
}
export interface MarketSnapshot<T> { currency: 'USD'; source: 'coinmarketcap' | 'coinlore' | 'kraken'; updated_at: number; data: T }
export interface PricePoint { time: number; price_usd: string }
export interface Market {
  quote: MarketSnapshot<{price_usd: string; market_cap_usd: string; circulating_supply: string; volume_24h_usd: string; change_24h_percent: number}> | null;
  chart: MarketSnapshot<PricePoint[]> | null;
  warnings: string[];
}
export interface Block {
  header: { hash: string; height: number; confirmations: number; time: number; difficulty: number;
    merkleroot: string; previousblockhash: string | null; nextblockhash: string | null };
  size: number; weight: number; transaction_count: number; txids: string[];
  offset: number; next_offset: number | null;
}
export interface Transaction {
  txid: string; block_hash: string | null; confirmations: number; block_time: number | null;
  size: number; vsize: number; weight: number; coinbase: boolean; signals_rbf: boolean; total_output_sat: string;
  inputs: { txid: string | null; vout: number | null; sequence: number }[];
  outputs: { index: number; value_sat: string; address: string | null; kind: string;
    op_return?: {script_hex: string; script_bytes: number; data_hex: string; data_bytes: number; push_count: number; text: string | null; truncated: boolean; decode_error: string | null} }[];
  input_count: number; output_count: number; input_offset: number; output_offset: number;
  next_input_offset: number | null; next_output_offset: number | null;
}
export interface Address {
  address: string; address_type: string; confirmed_balance_sat: string; unconfirmed_delta_sat: string;
  total_received_sat: string; total_sent_sat: string; confirmed_transactions: number;
  unconfirmed_transactions: number; confirmed_utxos: number;
}
export interface AddressHistory {
  address: string; transactions: { txid: string; block_height: number; block_hash: string;
    block_time: number; fee_sat: string; vsize: number; value_change_sat: string }[];
  next_cursor: string | null;
}
export interface TransactionFlow {
  txid: string;
  inputs: {address: string | null; txid: string | null; index: number; value_sat: string | null; coinbase: boolean; note?: string}[];
  outputs: {address: string | null; txid: string | null; index: number; value_sat: string | null; coinbase: boolean; note?: string}[];
  input_count: number; output_count: number; input_offset: number; output_offset: number;
  next_input_offset: number | null; next_output_offset: number | null;
}
export interface AmlReport {
  address: string; network: 'mainnet'; source: 'publicaml'; updated_at: number; found: boolean;
  score: number | null; level: 'LOW' | 'MEDIUM' | 'HIGH' | 'CRITICAL' | null; label: string | null;
  direct_exposure: number | null; indirect_exposure: number | null;
  attributions: {axis: string; category: string}[];
  source_of_funds_risk: string | null; source_of_funds_complete: boolean | null;
  fund_sources: {label: string | null; category: string | null; percentage: number}[];
  risk_sources: {category: string | null; source: string | null; score: number; hops: number}[];
  counterparties: {id: string; label: string | null; category: string | null; transactions: number}[];
}
export interface Route {
  kind: 'overview' | 'block' | 'transaction' | 'address'; id: string;
  offset: number; inputOffset: number; outputOffset: number; blockHash: string; after: string;
}
