import { fileURLToPath } from 'node:url';
import { readdirSync } from 'node:fs';
import { join } from 'node:path';
import { defineConfig } from 'vite';

function staticPages(directory: string, url = '/'): string[] {
  const entries = readdirSync(directory, { withFileTypes: true });
  return [
    ...(entries.some((entry) => entry.name === 'index.html') ? [url] : []),
    ...entries.filter((entry) => entry.isDirectory()).flatMap((entry) =>
      staticPages(join(directory, entry.name), `${url}${entry.name}/`)),
  ];
}

const pages = new Set(staticPages(fileURLToPath(new URL('./site/', import.meta.url))));

export default defineConfig({
  appType: 'mpa',
  publicDir: 'site',
  plugins: [
    {
      name: 'directory-indexes',
      configureServer(server) {
        // Serve HTML unchanged, without Vite's injected client script.
        server.middlewares.use((request, response, next) => {
          const [path, query] = (request.url ?? '/').split('?');
          const page = path.endsWith('/') ? path : `${path}/`;
          if (page === '/bitcoin-explorer/' && query) {
            response.setHeader('X-Robots-Tag', 'noindex, follow');
          }
          if (pages.has(page)) {
            request.url = `${page}index.html${query === undefined ? '' : `?${query}`}`;
          }
          next();
        });
      },
    },
  ],
  server: {
    host: '127.0.0.1',
    headers: {
      'X-Content-Type-Options': 'nosniff',
      'Referrer-Policy': 'no-referrer',
    },
    proxy: {
      '/api': {
        target: process.env.API_PROXY_TARGET ?? 'http://127.0.0.1:3000',
        changeOrigin: true,
        timeout: 30000,
        proxyTimeout: 30000,
      },
    },
  },
});
