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
      page = <><h1>QBitcoin App</h1><p>Explorer, wallet and tools are being built. Choose a section to see its current status.</p></>;
      break;
    default: page = <><h1>Page not found</h1><a href="/app/">Return to the app</a></>;
  }

  return <>
    <a className="skip-link" href="#main">Skip to content</a>
    <header>
      <a className="brand" href="/">QBitcoin</a>
      <nav aria-label="App navigation">
        <a href="/app/" aria-current={path === '/app' ? 'page' : undefined}>App</a>
        <a href="/app/explorer/" aria-current={path === '/app/explorer' ? 'page' : undefined}>Explorer</a>
        <a href="/app/wallet/" aria-current={path === '/app/wallet' ? 'page' : undefined}>Wallet</a>
        <a href="/app/tools/" aria-current={path === '/app/tools' ? 'page' : undefined}>Tools</a>
      </nav>
    </header>
    <main id="main">
      <PageBoundary><Suspense fallback={<p role="status">Loading page…</p>}>{page}</Suspense></PageBoundary>
    </main>
    <footer><a href="/security/">Security</a> · QBitcoin development preview</footer>
  </>;
}

createRoot(document.getElementById('root')!).render(<StrictMode><App /></StrictMode>);

