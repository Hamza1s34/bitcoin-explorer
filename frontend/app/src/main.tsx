import { Component, lazy, StrictMode, Suspense, type ReactNode } from 'react';
import { createRoot } from 'react-dom/client';

const Explorer = lazy(() => import('./pages/Explorer'));
const Wallet = lazy(() => import('./pages/Wallet'));
const Tools = lazy(() => import('./pages/Tools'));

class PageBoundary extends Component<{ children: ReactNode }, { failed: boolean }> {
  state = { failed: false };

  static getDerivedStateFromError() {
    return { failed: true };
  }

  render() {
    if (this.state.failed) {
      return <p role="alert">This page could not load. <a href={window.location.pathname}>Try again</a>.</p>;
    }
    return this.props.children;
  }
}

function App() {
  const path = window.location.pathname.replace(/\/$/, '');
  let page: ReactNode;
  switch (path) {
    case '/app/explorer': page = <Explorer />; break;
    case '/app/wallet': page = <Wallet />; break;
    case '/app/tools': page = <Tools />; break;
    case '/app':
      page = <>
        <div className="app-heading"><p className="eyebrow">Your Bitcoin workspace</p><h1>Clarity at every step.</h1><p>Explore the interface. Get to know the tools. This is a development preview.</p></div>
        <div className="grid-three">
          <article className="product-card"><h2>Explorer</h2><p>A focused view of blocks and transactions. Sample data, clearly labeled.</p><a className="text-link" href="/app/explorer/">Open explorer preview →</a></article>
          <article className="product-card"><h2>Wallet</h2><p>Local keys. Clear actions. A calm preview of the planned wallet experience.</p><a className="text-link" href="/app/wallet/">Open wallet preview →</a></article>
          <article className="product-card"><h2>Tools</h2><p>A roadmap of 40 focused utilities for working with Bitcoin.</p><a className="text-link" href="/app/tools/">Explore the toolkit →</a></article>
        </div>
      </>;
      break;
    default: page = <><h1>Page not found</h1><a href="/app/">Return to the app</a></>;
  }

  return <>
    <a className="skip-link" href="#main">Skip to content</a>
    <header>
      <a className="brand" href="/"><img src="/assets/brand/qbitcoin-mark-128.webp" width="36" height="36" alt="" /><span>QBitcoin</span></a>
      <nav aria-label="App navigation">
        <a href="/app/" aria-current={path === '/app' ? 'page' : undefined}>App</a>
        <a href="/app/explorer/" aria-current={path === '/app/explorer' ? 'page' : undefined}>Explorer</a>
        <a href="/app/wallet/" aria-current={path === '/app/wallet' ? 'page' : undefined}>Wallet</a>
        <a href="/app/tools/" aria-current={path === '/app/tools' ? 'page' : undefined}>Tools</a>
      </nav>
      <a className="header-action" href="/">Back to website →</a>
    </header>
    <main id="main">
      <div className="app-content"><PageBoundary><Suspense fallback={<p role="status">Loading page…</p>}>{page}</Suspense></PageBoundary></div>
    </main>
    <footer><div className="footer-bottom"><span>QBitcoin · Development preview</span><span><a href="/security/">Security</a><a href="/tools/">Tool directory</a><a href="/brand-assets/">Brand assets</a></span></div></footer>
  </>;
}

createRoot(document.getElementById('root')!).render(<StrictMode><App /></StrictMode>);
