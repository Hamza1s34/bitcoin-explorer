export default function Tools() {
  return <>
    <div className="app-heading"><p className="eyebrow">The toolkit</p><h1>Small tools. Useful answers.</h1><p>Interactive tools are under development. Explore the purpose and planned workflow of each utility.</p></div>
    <div className="notice"><p><strong>Roadmap preview.</strong> No calculators, wallet generators or live lookups are available yet.</p></div>
    <div className="grid-three">{[
      ['bitcoin-fee-estimator', 'Fee estimator', 'Understand fee rate and virtual size.'],
      ['bitcoin-transaction-decoder', 'Transaction decoder', 'Read the structure of a transaction.'],
      ['btc-satoshi-converter', 'BTC to satoshis', 'Work with exact Bitcoin denominations.'],
      ['bitcoin-address-validator', 'Address validator', 'Understand format and network checks.'],
      ['psbt-decoder', 'PSBT decoder', 'Inspect signing metadata and outputs.'],
      ['bitcoin-utxo-checker', 'UTXO checker', 'Understand unspent transaction outputs.'],
    ].map(([slug, title, description]) => <article className="product-card" key={slug}><span className="tag">Planned</span><h2>{title}</h2><p>{description}</p><a className="text-link" href={`/tools/${slug}/`}>Read the overview →</a></article>)}</div>
    <div className="actions"><a className="button secondary" href="/tools/">Browse all 40 planned tools →</a></div>
  </>;
}
