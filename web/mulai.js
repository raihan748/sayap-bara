// Memuat modul Rust dan model, lalu menyerahkan semuanya ke permainan.
import init, * as sb from './sb.js';

const ASET = /*ASET*/{};
const WASM = /*WASM*/[];
const id = n => document.getElementById(n), akar = document.documentElement;
const kabar = id('kabar'), batang = document.querySelector('.muat');

let selesai = 0;
const total = WASM[1] + Object.values(ASET).reduce((a, [, n]) => a + n, 0);

/** Unduh sambil melaporkan kemajuan. */
async function ambil([berkas, ukuran]) {
  const r = await fetch(new URL(berkas, import.meta.url));
  if (!r.ok) throw new Error(`${berkas}: ${r.status}`);
  const baca = r.body.getReader(), potong = [];
  let n = 0;
  for (;;) {
    const { done, value } = await baca.read();
    if (done) break;
    potong.push(value); n += value.length; selesai += value.length;
    const k = Math.min(1, selesai / total);
    akar.style.setProperty('--unduh', k);
    batang.setAttribute('aria-valuenow', Math.round(k * 100));
    if (k === 1) kabar.textContent = 'Menyusun gunung, desa, dan hutan';
  }
  if (n !== ukuran) throw new Error(`${berkas}: terpotong`);
  return new Blob(potong);
}

/** Hentikan permainan dengan penjelasan dan jalan keluarnya. */
function gagal(pesan, e) {
  if (e) console.error(e);
  document.body.dataset.layar = 'muat';
  document.body.classList.add('gagal');
  kabar.textContent = pesan;
  id('ulang').hidden = false;
  id('ulang').focus();
}

id('ulang').onclick = () => location.reload();
id('terbang').onclick = () => sb.terbang();
id('cara').onclick = e => e.currentTarget.setAttribute('aria-expanded', document.body.classList.toggle('kendali-buka'));
id('kanvas').addEventListener('webglcontextlost', e => {
  e.preventDefault();
  gagal('Kartu grafis berhenti merespons. Tutup tab lain yang berat, lalu muat ulang.');
});
window.addEventListener('sb-gagal', e => gagal('Permainan terhenti karena gambarnya gagal dibuat. Muat ulang untuk mencoba lagi.', e.detail));

// pesan antarpintu tidak diperlambat browser saat tab di latar belakang, tidak seperti pewaktu dan bingkai
const pintu = new MessageChannel();
const jeda = () => new Promise(r => { pintu.port1.onmessage = r; pintu.port2.postMessage(0); });

async function pasang(nama, blob) {
  if (nama.endsWith('.sbm')) sb.pasang_model(nama.slice(0, -4), new Uint8Array(await blob.arrayBuffer()));
  else sb.pasang_gambar(nama.slice(0, -5), await createImageBitmap(blob, { premultiplyAlpha: 'none', colorSpaceConversion: 'none' }));
}

async function mulai() {
  if (!document.createElement('canvas').getContext('webgl2')) {
    return gagal('Browser ini belum mendukung WebGL2. Perbarui browser, atau buka lewat Chrome, Edge, Firefox, atau Safari versi terbaru.');
  }
  // semua diunduh bersamaan; pulau mulai disusun begitu modulnya tiba
  const isi = Object.entries(ASET).map(([nama, a]) => { const p = ambil(a); p.catch(() => {}); return [nama, p]; });
  let modul;
  try { modul = await (await ambil(WASM)).arrayBuffer(); } catch (e) { return gagal('Unduhan terputus. Periksa sambungan internet, lalu muat ulang.', e); }
  try { await init({ module_or_path: modul }); sb.mulai(); } catch (e) { return gagal('Permainan tidak bisa dijalankan di perangkat ini. Perbarui browser, lalu muat ulang.', e); }
  const pulau = (async () => { while (!sb.susun()) await jeda(); })();
  pulau.catch(() => {});
  for (const [nama, p] of isi) {
    let blob;
    try { blob = await p; } catch (e) { return gagal('Unduhan terputus. Periksa sambungan internet, lalu muat ulang.', e); }
    try { await pasang(nama, blob); } catch (e) { return gagal('Sebagian gambar tidak bisa dibuka di perangkat ini. Perbarui browser, lalu muat ulang.', e); }
  }
  try { await pulau; } catch (e) { return gagal('Pulau gagal disusun. Muat ulang untuk mencoba lagi.', e); }
  sb.siap();
  window.sb = sb;
}
mulai();
