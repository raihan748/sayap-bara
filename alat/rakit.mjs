// Merakit permainan menjadi situs statis di dist/.
//   node alat/rakit.mjs           rilis penuh
//   node alat/rakit.mjs --cepat   tanpa wasm-opt, untuk mencoba-coba
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cpSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { brotliCompressSync, constants } from 'node:zlib';
import { homedir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const alat = dirname(fileURLToPath(import.meta.url)), akar = dirname(alat), cepat = process.argv.includes('--cepat');
const jalan = (cmd, args) => execFileSync(cmd, args, { cwd: akar, stdio: 'inherit' });
const br = b => brotliCompressSync(b, { params: { [constants.BROTLI_PARAM_QUALITY]: cepat ? 5 : 11, [constants.BROTLI_PARAM_SIZE_HINT]: b.length } }).length;
const kb = n => (n / 1024).toFixed(0).padStart(6) + ' KB';

// pesan galat Rust memuat jalur folder komputer perakit; samarkan sebelum masuk ke berkas yang diunggah
const rumah = process.env.CARGO_HOME || join(homedir(), '.cargo');
process.env.CARGO_ENCODED_RUSTFLAGS = [[rumah, 'cargo'], [akar, 'sb'], [homedir(), '~']].reverse().map(([a, b]) => `--remap-path-prefix=${a}=${b}`).join('\x1f');
jalan('cargo', ['build', '-p', 'sb_app', '--target', 'wasm32-unknown-unknown', '--profile', cepat ? 'cepat' : 'release']);
const kerja = join(akar, 'target', 'rakit');
rmSync(kerja, { recursive: true, force: true });
jalan('wasm-bindgen', [`target/wasm32-unknown-unknown/${cepat ? 'cepat' : 'release'}/sb_app.wasm`, '--out-dir', kerja, '--out-name', 'sb', '--target', 'web', '--no-typescript', '--remove-name-section', '--remove-producers-section']);

let wasm = readFileSync(join(kerja, 'sb_bg.wasm'));
if (!cepat) {
  // hanya fitur yang sudah ada di semua browser ber-WebGL2; --all-features menghasilkan berkas yang ditolak browser
  const FITUR = ['mutable-globals', 'sign-ext', 'nontrapping-float-to-int', 'bulk-memory', 'multivalue', 'reference-types'].map(f => '--enable-' + f);
  // wasm-opt kadang memperbesar hasil terkompresi. Pakai yang benar-benar lebih kecil diunduh.
  const keluar = join(kerja, 'opt.wasm');
  jalan(process.execPath, [join(alat, 'node_modules/binaryen/bin/wasm-opt'), join(kerja, 'sb_bg.wasm'), '-O3', ...FITUR, '-o', keluar]);
  const opt = readFileSync(keluar), a = br(wasm), b = br(opt);
  console.log(`wasm-opt: ${kb(a)} -> ${kb(b)} brotli, ${b < a ? 'dipakai' : 'tidak dipakai'}`);
  if (b < a) wasm = opt;
}

if (!WebAssembly.validate(wasm)) throw new Error('modul wasm tidak sah menurut mesin V8, tidak akan jalan di browser');

for (const j of [homedir(), homedir().replaceAll('\\', '/')]) if (wasm.includes(j)) throw new Error('modul wasm masih memuat jalur folder pribadi');

const dist = join(akar, 'dist'), aset = join(dist, 'aset');
rmSync(dist, { recursive: true, force: true });
mkdirSync(aset, { recursive: true });
const sidik = b => createHash('sha256').update(b).digest('hex').slice(0, 10);
const tulis = (nama, eks, isi) => { const f = `${nama}-${sidik(isi)}.${eks}`; writeFileSync(join(aset, f), isi); return f; };

const fWasm = tulis('sb', 'wasm', wasm);
const fSb = tulis('sb', 'js', Buffer.from(readFileSync(join(kerja, 'sb.js'), 'utf8').replaceAll('sb_bg.wasm', fWasm)));
// daftar model: nama asli -> [alamat, ukuran], supaya kemajuan muat dihitung dari ukuran sebenarnya
// tubuh naga selain Bara diunduh saat pertama kali diperlukan
const jadi = join(akar, 'model/jadi'), daftar = {}, nanti = {};
for (const f of readdirSync(jadi)) { const i = f.lastIndexOf('.'), isi = readFileSync(join(jadi, f)); (/^(wyvern|ular|amfiter|kolosal|pari|akarmurka|watumurka|penelankapal|kidungbeku|wulan|raka|penunggang|gerhana|sitopeng)/.test(f) ? nanti : daftar)[f] = [tulis(f.slice(0, i), f.slice(i + 1), isi), isi.length]; }
const js = readFileSync(join(akar, 'web/mulai.js'), 'utf8').replace('./sb.js', './' + fSb).replace('/*ASET*/{}', JSON.stringify(daftar)).replace('/*NANTI*/{}', JSON.stringify(nanti)).replace('/*WASM*/[]', JSON.stringify([fWasm, wasm.length]));
const fJs = tulis('mulai', 'js', Buffer.from(js));

let html = readFileSync(join(akar, 'web/index.html'), 'utf8');
let css = readFileSync(join(akar, 'web/gaya.css'), 'utf8') + '\n' + readFileSync(join(akar, 'web/antarmuka.css'), 'utf8');
for (const [paket, berkas] of [
  ['barlow-semi-condensed', 'barlow-semi-condensed-latin-600-normal.woff2'],
  ['barlow-semi-condensed', 'barlow-semi-condensed-latin-700-normal.woff2'],
  ['grenze-gotisch', 'grenze-gotisch-latin-800-normal.woff2'],
]) {
  const nama = tulis(berkas.replace('.woff2', ''), 'woff2', readFileSync(join(alat, 'node_modules/@fontsource', paket, 'files', berkas)));
  css = css.replaceAll(berkas, nama);
  html = html.replaceAll(berkas, nama);
}
css = css.replaceAll('aset/naga.webp', tulis('naga', 'webp', readFileSync(join(akar, 'web/naga.webp'))));
const fCss = tulis('gaya', 'css', Buffer.from(css));
html = html.replaceAll('aset/gaya.css', `aset/${fCss}`).replaceAll('aset/mulai.js', `aset/${fJs}`).replaceAll('aset/sb.wasm', `aset/${fWasm}`);
writeFileSync(join(dist, 'index.html'), html);
cpSync(join(akar, 'web/ikon.svg'), join(dist, 'ikon.svg'));
// Vercel membaca vercel.json di akar repo lalu menyajikan dist/ yang ikut disimpan di git. Aturan keamanannya disalin untuk alat/sajikan.mjs.
writeFileSync(join(dist, 'vercel.json'), JSON.stringify({ headers: JSON.parse(readFileSync(join(akar, 'vercel.json'), 'utf8')).headers }, null, 2) + '\n');
writeFileSync(join(dist, 'LISENSI-HURUF.txt'), ['barlow-semi-condensed', 'grenze-gotisch'].map(p => readFileSync(join(alat, 'node_modules/@fontsource', p, 'LICENSE'), 'utf8')).join('\n\n----------------\n\n'));

let mentah = 0, kecil = 0;
for (const f of [join(dist, 'index.html'), ...readdirSync(aset).map(f => join(aset, f))]) {
  const b = readFileSync(f), c = /woff2|webp/.test(f) ? b.length : br(b);
  mentah += b.length; kecil += c;
  console.log(kb(b.length), kb(c), 'br ', f.slice(dist.length + 1));
}
console.log(kb(mentah), kb(kecil), 'br  JUMLAH');
