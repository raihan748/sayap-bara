// Menyajikan dist/ di komputer sendiri, dengan kompresi dan aturan keamanan dari vercel.json yang sama.
// Dengan --potret, halaman boleh menitipkan lembar potret naga lewat POST /potret; disimpan ke web/naga.webp.
import { createServer } from 'node:http';
import { readFileSync, writeFileSync } from 'node:fs';
import { extname, join, normalize, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync, constants } from 'node:zlib';

const dist = join(dirname(dirname(fileURLToPath(import.meta.url))), 'dist');
const jenis = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.woff2': 'font/woff2', '.webp': 'image/webp', '.sbm': 'application/octet-stream', '.svg': 'image/svg+xml', '.webmanifest': 'application/manifest+json', '.txt': 'text/plain; charset=utf-8' };
/** Aturan vercel.json untuk satu alamat, dibaca ulang supaya hasil rakitan baru langsung berlaku. */
const aturan = p => {
  const h = {};
  for (const a of JSON.parse(readFileSync(join(dist, 'vercel.json'), 'utf8')).headers) if (new RegExp(`^${a.source}$`).test(p)) for (const { key, value } of a.headers) h[key.toLowerCase()] = value;
  return h;
};
const port = Number(process.argv.find(a => a.startsWith('--port='))?.slice(7) || process.env.PORT || 8124);
const potret = process.argv.includes('--potret');
createServer((q, r) => {
  if (potret && q.method === 'POST' && q.url === '/potret') {
    const isi = [];
    q.on('data', b => isi.push(b)).on('end', () => { writeFileSync(join(dirname(dist), 'web/naga.webp'), Buffer.concat(isi)); r.writeHead(204).end(); });
    return;
  }
  let p = normalize(decodeURIComponent(new URL(q.url, 'http://x').pathname)).replace(/^[\\/]+/, '');
  if (!p || p === '.') p = 'index.html';
  try {
    if (p.startsWith('..')) throw 0;
    let b = readFileSync(join(dist, p)); const e = extname(p), h = { ...aturan('/' + p.replaceAll('\\', '/')), 'content-type': jenis[e] || 'application/octet-stream', 'cache-control': 'no-store' };
    if (e !== '.woff2' && e !== '.webp' && /\bbr\b/.test(q.headers['accept-encoding'] || '')) { b = brotliCompressSync(b, { params: { [constants.BROTLI_PARAM_QUALITY]: 5 } }); h['content-encoding'] = 'br'; }
    r.writeHead(200, h).end(b);
  } catch { r.writeHead(404).end('tidak ada'); }
}).listen(port, '127.0.0.1', () => console.log('http://127.0.0.1:' + port));
