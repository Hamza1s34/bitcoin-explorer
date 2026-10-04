import { cpSync, rmSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const source = fileURLToPath(new URL('../site/', import.meta.url));
const output = fileURLToPath(new URL('../dist/', import.meta.url));
rmSync(output, { recursive: true, force: true });
cpSync(source, output, { recursive: true });
console.log('Copied HTML, CSS and native JavaScript modules to dist; no framework runtime.');
