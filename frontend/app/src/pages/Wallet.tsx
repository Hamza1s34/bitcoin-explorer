export default function Wallet() {
  return <>
    <div className="app-heading"><p className="eyebrow">Wallet · Design preview</p><h1>Your Bitcoin. Your control.</h1><p>Creating, importing, signing and sending are not available yet.</p></div>
    <div className="notice"><p><strong>Do not enter a seed phrase or private key into this preview.</strong> This is not a working wallet and must not be used with real funds.</p></div>
    <div className="terminal wallet-preview">
      <div className="terminal-head"><span>Portfolio</span><span className="tag info">Sample data</span></div>
      <div className="terminal-body"><p className="balance">0.184021 <span className="muted">BTC</span></p><p className="fine-print">Illustrative balance · no wallet connected</p>
        <div className="actions"><button className="button" disabled>Send</button><button className="button secondary" disabled>Receive</button><button className="button secondary" disabled>Backup</button></div>
        <div className="wallet-asset"><span className="asset-symbol" aria-hidden="true">₿</span><span>Bitcoin<br /><small className="muted">Sample account</small></span><span className="mono">0.184021 BTC<br /><small className="muted">Demo balance</small></span></div>
      </div><div className="terminal-foot"><span>Non-custodial by design</span><a href="/security/">Security model →</a></div>
    </div>
  </>;
}
