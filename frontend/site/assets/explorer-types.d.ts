export type Source = 'publicnode' | 'tatum' | 'blockstream';
export interface Snapshot<T> { network: 'mainnet'; source: Source; updated_at: number; data: T }
export interface Overview {
  chain: Snapshot<{ height: number; best_block_hash: string; difficulty: number }>;
  mempool: Snapshot<{ transactions: number; vbytes: number }> | null;
  fees: Snapshot<{ requested_blocks: number; estimated_blocks: number; sat_vb: number | null }>[];
  blocks: Snapshot<{ hash: string; height: number; time: number; transactions: number }>[];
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
  outputs: { index: number; value_sat: string; address: string | null; kind: string }[];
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
export interface Route {
  kind: 'overview' | 'block' | 'transaction' | 'address'; id: string;
  offset: number; inputOffset: number; outputOffset: number; blockHash: string; after: string;
}
