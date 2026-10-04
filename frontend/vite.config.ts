import { fileURLToPath } from 'node:url';
import { readdirSync } from 'node:fs';
import { join } from 'node:path';
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

function staticPages(directory: string, url = '/'): string[] {
  const entries = readdirSync(directory, { withFileTypes: true });
  return [
    ...(entries.some((entry) => entry.name === 'index.html') ? [url] : []),
    ...entries.filter((entry) => entry.isDirectory()).flatMap((entry) =>
      staticPages(join(directory, entry.name), `${url}${entry.name}/`)),
  ];
}

const pages = new Set([
  ...staticPages(fileURLToPath(new URL('./site/', import.meta.url))),
  '/app/', '/app/explorer/', '/app/wallet/', '/app/tools/',
]);

export default defineConfig({
  appType: 'mpa',
  publicDir: 'site',
  plugins: [
    react(),
    {
      name: 'directory-indexes',
      configureServer(server) {
        // Public HTML is served unchanged; only /app entries use React.
        server.middlewares.use((request, _response, next) => {
          const [path, query] = (request.url ?? '/').split('?');
          const page = path.endsWith('/') ? path : `${path}/`;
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
        timeout: 5000,
        proxyTimeout: 5000,
      },
    },
  },
  build: {
    rollupOptions: {
      input: Object.fromEntries(
        ['index', 'explorer/index', 'wallet/index', 'tools/index'].map((page) => [
          page,
          fileURLToPath(new URL(`./app/${page}.html`, import.meta.url)),
        ]),
      ),
    },
  },
});
