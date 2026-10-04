export default function Explorer() {
  return <>
    <div className="app-heading"><p className="eyebrow">Explorer · Design preview</p><h1>The chain, at a glance.</h1><p>No live blockchain data is available in this preview. Search is under development.</p></div>
    <div className="terminal">
      <div className="terminal-head"><span>Bitcoin Explorer</span><span className="tag info">Sample data</span></div>
      <div className="terminal-body">
        <div className="search-preview">Transaction, address or block <span className="tag">Search unavailable</span></div>
        <div className="preview-heading"><span>Recent blocks</span><span className="mono muted">Illustrative mainnet view</span></div>
        <div className="block-chain">{[924178, 924179, 924180, 924181, 924182].map(height => <div className="block" key={height}><span>BLOCK</span><b>{height.toLocaleString('en-US')}</b><span>Sample block</span></div>)}</div>
        <dl className="preview-metrics"><div><dt>Latest block</dt><dd className="mono">924,182</dd></div><div><dt>Transactions</dt><dd className="mono">3,241</dd></div><div><dt>Size</dt><dd className="mono">1.78 MB</dd></div></dl>
        <div className="preview-heading">Recent transactions</div>
        <div className="table-wrap"><table><caption className="fine-print">Illustrative rows · no live lookup</caption><thead><tr><th scope="col">Transaction ID</th><th scope="col">Amount</th><th scope="col">Fee rate</th></tr></thead><tbody>
          {[['bc38f8…e991', '0.8200 BTC', '4 sat/vB'], ['8fac21…1aa2', '0.0130 BTC', '7 sat/vB'], ['a0e419…8c31', '0.0412 BTC', '5 sat/vB']].map(([id, amount, fee]) => <tr key={id}><td>{id}</td><td>{amount}</td><td>{fee}</td></tr>)}
        </tbody></table></div>
      </div><div className="terminal-foot"><span>Sample data only</span><a href="/bitcoin-explorer/">About the explorer →</a></div>
    </div>
  </>;
}
