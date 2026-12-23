// Menyajikan dist/ di komputer sendiri, dengan kompresi seperti Vercel.
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { extname, join, normalize, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync, constants } from 'node:zlib';

const dist = join(dirname(dirname(fileURLToPath(import.meta.url))), 'dist');
const jenis = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.woff2': 'font/woff2', '.webp': 'image/webp', '.sbm': 'application/octet-stream', '.svg': 'image/svg+xml', '.webmanifest': 'application/manifest+json', '.txt': 'text/plain; charset=utf-8' };
const port = Number(process.env.PORT || 8124);
createServer((q, r) => {
  let p = normalize(decodeURIComponent(new URL(q.url, 'http://x').pathname)).replace(/^[\\/]+/, '');
  if (!p || p === '.') p = 'index.html';
  try {
    if (p.startsWith('..')) throw 0;
    let b = readFileSync(join(dist, p)); const e = extname(p), h = { 'content-type': jenis[e] || 'application/octet-stream', 'cache-control': 'no-store', 'x-content-type-options': 'nosniff' };
    if (e !== '.woff2' && e !== '.webp' && /\bbr\b/.test(q.headers['accept-encoding'] || '')) { b = brotliCompressSync(b, { params: { [constants.BROTLI_PARAM_QUALITY]: 5 } }); h['content-encoding'] = 'br'; }
    r.writeHead(200, h).end(b);
  } catch { r.writeHead(404).end('tidak ada'); }
}).listen(port, '127.0.0.1', () => console.log('http://127.0.0.1:' + port));
