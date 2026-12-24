// Memuat modul Rust dan model, lalu menyerahkan semuanya ke permainan.
import init, * as sb from './sb.js';

const ASET = /*ASET*/{};
const NANTI = /*NANTI*/{};
const WASM = /*WASM*/[];
const id = n => document.getElementById(n), akar = document.documentElement;
const kabar = id('kabar'), batang = document.querySelector('.muat');

let selesai = 0;
const total = WASM[1] + Object.values(ASET).reduce((a, [, n]) => a + n, 0);

/**
 * Unduhan yang dicoba lagi, jedanya berlipat dua mulai satu detik. Jawaban 404 saat versi baru sedang
 * disebarkan bisa tersimpan di browser, jadi percobaan ulang melewati simpanan itu.
 */
async function minta(berkas, kali, baca = r => r) {
  for (let coba = 1; ; coba++) {
    try {
      const r = await fetch(new URL(berkas, import.meta.url), coba > 1 ? { cache: 'reload' } : {});
      if (!r.ok) throw new Error(`${berkas}: ${r.status}`);
      return await baca(r);
    } catch (galat) {
      if (coba >= kali) throw galat;
      await new Promise(r => setTimeout(r, 1000 * 2 ** (coba - 1)));
    }
  }
}

/** Unduh sambil melaporkan kemajuan. */
async function ambil([berkas, ukuran]) {
  const r = await minta(berkas, 4);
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
// panik di dalam wasm mematikan putaran bingkai; tanpa ini pemain hanya melihat gambar beku
window.addEventListener('error', e => {
  if (e.error instanceof WebAssembly.RuntimeError) gagal('Permainan terhenti karena kesalahan. Muat ulang untuk melanjutkan dari simpanan terakhir.');
});

// pesan antarpintu tidak diperlambat browser saat tab di latar belakang, tidak seperti pewaktu dan bingkai
const pintu = new MessageChannel();
const jeda = () => new Promise(r => { pintu.port1.onmessage = r; pintu.port2.postMessage(0); });

// HP dan perangkat bermemori kecil memakai tekstur setengah ukuran: bos dan tokoh 5 MB, bukan 21 MB per model; musuh kecil 1,3 MB
const KECIL = /^(bayang|kembar|pelontar|perisai|penyelam|pengikat|penyanyi|cermin|penelan|ranjau|ubur|topeng|pariinduk|kawanan)_/;
const hemat = (navigator.deviceMemory ?? 8) <= 4 || matchMedia('(pointer: coarse)').matches;
const olah = { premultiplyAlpha: 'none', colorSpaceConversion: 'none' };
async function pasang(nama, blob) {
  if (nama.endsWith('.sbm')) sb.pasang_model(nama.slice(0, -4), new Uint8Array(await blob.arrayBuffer()));
  else {
    const n = KECIL.test(nama) ? 512 : 1024;
    sb.pasang_gambar(nama.slice(0, -5), await createImageBitmap(blob, hemat && NANTI[nama] && nama.endsWith('_warna.webp') ? { ...olah, resizeWidth: n, resizeHeight: n, resizeQuality: 'high' } : olah));
  }
}

// naga baru: tubuhnya diunduh diam-diam, sementara itu ia memakai tubuh Bara
window.addEventListener('sb-model', async e => {
  for (const nama of [`${e.detail}_warna.webp`, `${e.detail}_tinggi.webp`, `${e.detail}_arah.webp`, `${e.detail}.sbm`]) {
    const a = NANTI[nama];
    if (!a) continue;
    try { await pasang(nama, await minta(a[0], 7, r => r.blob())); } catch (galat) { console.warn('Model belum terunduh', galat); }
  }
});
window.addEventListener('sb-ekspor', async e => {
  const u = URL.createObjectURL(new Blob([e.detail], { type: 'application/json' }));
  const t = document.createElement('a');
  t.href = u; t.download = 'sayap-bara-simpanan.json'; t.click();
  setTimeout(() => URL.revokeObjectURL(u), 1000);
});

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
