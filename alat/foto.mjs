// Memotret musuh dan tokoh dari dalam permainan, tanpa layar.
//   node alat/foto.mjs bayang topeng     tiap nama menjadi bukti/<nama>.jpg: sebelum, sesudah, samping, belakang, menyerang, jarak main
//   node alat/foto.mjs --kejar           misi kejar dari kamera pemain, menjadi bukti/kejar.jpg
// Perlu dist/ (node alat/rakit.mjs --cepat). Model dibaca langsung dari model/jadi, jadi tidak perlu merakit ulang tiap kali memahat.
// Pembandingnya bukti/sebelum/<nama>.jpg dan <nama>_rona.jpg; kalau tidak ada, kotaknya kosong.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { dirname, extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';

const akar = dirname(dirname(fileURLToPath(import.meta.url))), PORTA = 8131, W = 960, H = 640;
const chrome = process.env.CHROME || 'C:/Program Files/Google/Chrome/Application/chrome.exe';
const JENIS = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.woff2': 'font/woff2', '.webp': 'image/webp', '.jpg': 'image/jpeg', '.svg': 'image/svg+xml' };
// nomor di film.rs dan jari-jari makhluk di permainan
const DAFTAR = { bayang: [0, 3], kembar: [1, 2.8], pelontar: [2, 4], perisai: [3, 4.5], penyelam: [4, 3], pengikat: [5, 3], penyanyi: [6, 3.5], cermin: [7, 3.5], penelan: [8, 5], ranjau: [9, 3], ubur: [10, 4], topeng: [11, 3.5], pariinduk: [12, 7], kawanan: [20, 1.75], sitopeng: [21, 6] };

const minta = process.argv.slice(2), nama = minta.filter(n => DAFTAR[n]);
if (!nama.length && !minta.includes('--kejar')) { console.error(`Sebutkan nama: ${Object.keys(DAFTAR).join(' ')}, atau --kejar`); process.exit(1); }

const peladen = createServer((q, r) => {
  const p = normalize(decodeURIComponent(new URL(q.url, 'http://x').pathname)).replaceAll('\\', '/').replace(/^\/+/, '');
  const f = /^(model|bukti)\//.test(p) ? join(akar, p) : join(akar, 'dist', p || 'index.html');
  try { const isi = readFileSync(f); r.writeHead(200, { 'content-type': JENIS[extname(f)] || 'application/octet-stream', 'cache-control': 'no-store' }).end(isi); } catch { r.writeHead(404).end(); }
});
await new Promise((ok, tolak) => peladen.once('error', tolak).listen(PORTA, '127.0.0.1', ok));

const profil = mkdtempSync(join(tmpdir(), 'sb-foto-')), cdp = 9300 + Math.floor(Math.random() * 500);
const c = spawn(chrome, ['--headless=new', `--remote-debugging-port=${cdp}`, `--user-data-dir=${profil}`, '--window-size=1280,720', '--no-first-run', '--no-default-browser-check', '--mute-audio', '--disable-extensions', '--ignore-gpu-blocklist', '--enable-gpu', '--use-angle=d3d11', 'about:blank'], { stdio: 'ignore' });
let laman;
for (let i = 0; i < 80 && !laman; i++) { await new Promise(r => setTimeout(r, 150)); try { laman = (await (await fetch(`http://127.0.0.1:${cdp}/json`)).json()).find(x => x.type === 'page'); } catch {} }
const ws = new WebSocket(laman.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r);
let n = 0; const tunggu = new Map(), galat = [];
ws.onmessage = m => {
  const d = JSON.parse(m.data);
  if (d.id) { tunggu.get(d.id)?.(d); tunggu.delete(d.id); }
  else if (d.method === 'Runtime.exceptionThrown') galat.push(d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text);
  else if (d.method === 'Runtime.consoleAPICalled' && /error|warning/.test(d.params.type)) galat.push(d.params.args.map(a => a.value ?? a.description).join(' '));
};
const kirim = (method, params = {}) => new Promise(r => { const id = ++n; tunggu.set(id, r); ws.send(JSON.stringify({ id, method, params })); });
const nilai = async kode => { const r = await kirim('Runtime.evaluate', { expression: `(async()=>{${kode}})()`, awaitPromise: true, returnByValue: true }); if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description); return r.result?.result?.value; };
const simpan = (f, url) => { mkdirSync(join(akar, 'bukti'), { recursive: true }); writeFileSync(join(akar, 'bukti', f), Buffer.from(url.split(',')[1], 'base64')); console.log(`bukti/${f}`); };
await kirim('Runtime.enable'); await kirim('Page.enable');
const muat = async () => {
  await kirim('Page.navigate', { url: `http://127.0.0.1:${PORTA}/` });
  for (let i = 0; ; i++) { await new Promise(r => setTimeout(r, 200)); try { if (await nilai('return !!window.sb')) break; } catch {} if (i > 200) throw new Error('permainan tidak termuat'); }
  await nilai(`window.P = {
  async pasang(n) { const o = { premultiplyAlpha: 'none', colorSpaceConversion: 'none' }; for (const e of ['_warna.webp', '_arah.webp', '.sbm']) { const r = await fetch('/model/jadi/' + n + e); if (!r.ok) continue; const b = await r.blob(); if (e === '.sbm') sb.pasang_model(n, new Uint8Array(await b.arrayBuffer())); else sb.pasang_gambar(n + e.slice(0, -5), await createImageBitmap(b, o)); } },
  sosok(j, r, fase, warna, aksi) { const a = [8, j, 0, 330, 0, 0, 0, 0, r, fase, 0, ...warna, .35, ...aksi]; while (a.length < 24) a.push(0); return a; },
  gambar(dari, ke, isi) { for (let i = 0; i < 3; i++) sb.sb_film(new Float32Array([...dari, ...ke, .75, 0, 0, 0, .36, .6, ...Array(12).fill(0)]), new Float32Array([]), new Float32Array(isi), 1 / 60, false); return document.getElementById('kanvas'); },
  async lembar(kotak, kolom) { const k = document.createElement('canvas'), w = 800, h = 534; k.width = w * kolom; k.height = h * Math.ceil(kotak.length / kolom); const g = k.getContext('2d'); g.fillStyle = '#14121a'; g.fillRect(0, 0, k.width, k.height); g.font = 'bold 30px sans-serif'; g.lineWidth = 6;
    for (const [i, [judul, url]] of kotak.entries()) { const x = i % kolom * w, y = Math.floor(i / kolom) * h, m = new Image(); m.src = url; try { await m.decode(); const s = Math.max(w / m.width, h / m.height); g.save(); g.beginPath(); g.rect(x, y, w, h); g.clip(); g.drawImage(m, x + (w - m.width * s) / 2, y + (h - m.height * s) / 2, m.width * s, m.height * s); g.restore(); } catch {} g.strokeText(judul, x + 12, y + 36); g.fillStyle = '#fff'; g.fillText(judul, x + 12, y + 36); } return k.toDataURL('image/jpeg', .9); } };`);
};
if (nama.length) { await muat(); await nilai(`sb.sb_film_siap(${W}, ${H}, 3); P.gambar([0, 330, 9], [0, 330, 0], []); sb.sb_film_siap(${W}, ${H}, 3);`); }
for (const m of nama) {
  const [j, r] = DAFTAR[m], y = 330, d = 3.4 * r, rona = '[.31,.22,.42,1]', putih = '[1,1,1,1]';
  const f = (judul, dari, w, fase, aksi = '[0,0]') => `[${JSON.stringify(judul)}, P.gambar(${JSON.stringify(dari)}, [0,${y},0], P.sosok(${j},${r},${fase},${w},${aksi})).toDataURL('image/jpeg', .92)]`;
  const depan = [Math.sin(.55) * d, y + .25 * d, Math.cos(.55) * d];
  const lama = x => existsSync(join(akar, 'bukti/sebelum', x + '.jpg')) ? `/bukti/sebelum/${x}.jpg` : '';
  simpan(`${m}.jpg`, await nilai(`await P.pasang('${m}'); return P.lembar([['sebelum','${lama(m)}'],${f('sesudah', depan, putih, .4)},${f('samping', [d, y + .1 * d, 0], putih, .9)},
    ['sebelum, rona permainan','${lama(m + '_rona')}'],${f('sesudah, rona permainan', depan, rona, .4)},${f('belakang', [-.5 * d, y + .45 * d, -.8 * d], putih, 1.3)},
    ${f('ancang-ancang', depan, putih, .4, '[1,.44]')},${f('menyerang', depan, putih, .4, '[1,.6]')},${f('jarak main 45 m', [12, y + 6, 43], rona, .7)}], 3)`));
}
if (minta.includes('--kejar')) {
  // halaman dimuat ulang: sesudah mode film, kanvas tetap menampilkan bingkai film
  await muat(); await new Promise(r => setTimeout(r, 4000));
  await nilai(`document.getElementById('terbang').click()`); await new Promise(r => setTimeout(r, 2500));
  for (let i = 0; i < 3; i++) { for (const type of ['keyDown', 'keyUp']) await kirim('Input.dispatchKeyEvent', { type, key: ' ', code: 'Space', windowsVirtualKeyCode: 32 }); await new Promise(r => setTimeout(r, 400)); }
  await nilai(`await P.pasang('sitopeng'); sb.sb_uji('desa'); sb.sb_uji('tujuan:2.1'); sb.sb_maju(5);`);
  const url = [];
  for (const [jauh, sisi, y] of [[42, 0, -9], [36, 12, -7], [50, 5, -8], [44, -18, -9]]) {
    await nilai(`const g = () => JSON.parse(sb.sb_uji('')).sasaran; let p = g(); sb.sb_uji('taruh:' + [p[0] + 60, p[1] + 4, p[2] + 60, -2.356]); sb.sb_maju(240); const a = g(); sb.sb_maju(20); const q = g(); let x = q[0] - a[0], z = q[2] - a[2], l = Math.hypot(x, z) || 1; x /= l; z /= l;
      sb.sb_uji('taruh:' + [q[0] - x * ${jauh} + z * ${sisi}, q[1] + ${y}, q[2] - z * ${jauh} - x * ${sisi}, Math.atan2(x, z)]); sb.sb_maju(76);`);
    url.push('data:image/jpeg;base64,' + (await kirim('Page.captureScreenshot', { format: 'jpeg', quality: 90 })).result.data);
  }
  simpan('kejar.jpg', await nilai(`return P.lembar(${JSON.stringify(url)}.map((u, i) => ['kejar ' + (i + 1), u]), 2)`));
}
console.log(galat.length ? `Galat di halaman:\n${[...new Set(galat)].slice(0, 5).join('\n')}` : 'tanpa galat di halaman');
// sambungan bisa putus sebelum jawabannya sampai, jadi jangan ditunggu tanpa batas
await Promise.race([kirim('Browser.close'), new Promise(r => setTimeout(r, 1500))]);
c.kill(); peladen.close();
await new Promise(r => setTimeout(r, 900));
try { rmSync(profil, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }); } catch {}
process.exit(galat.length ? 1 : 0);
