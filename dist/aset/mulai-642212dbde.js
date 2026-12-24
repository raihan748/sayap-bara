// Memuat modul Rust dan model, lalu menyerahkan semuanya ke permainan.
import init, * as sb from './sb-a97eb19a46.js';

const ASET = {"adat.sbm":["adat-53462c63e0.sbm",748416],"bara.sbm":["bara-d905e2c44f.sbm",307392],"bara_tinggi.webp":["bara_tinggi-ca7ad5faa2.webp",89830],"bara_warna.webp":["bara_warna-48cde90531.webp",136856],"benda.sbm":["benda-0eb0fa8d6f.sbm",371212],"daun.webp":["daun-27a56078b4.webp",21514],"musuh.sbm":["musuh-15c17a6c98.sbm",506884],"pohon.sbm":["pohon-86bf467620.sbm",82776],"rumah.sbm":["rumah-ba6b917b7a.sbm",184188]};
const NANTI = {"akarmurka.sbm":["akarmurka-89dab00f09.sbm",1168032],"akarmurka_arah.webp":["akarmurka_arah-2ebd1b03af.webp",452062],"akarmurka_warna.webp":["akarmurka_warna-ec51ed4eb2.webp",280018],"amfiter.sbm":["amfiter-78587a26e0.sbm",281984],"amfiter_tinggi.webp":["amfiter_tinggi-3ae0fabf9e.webp",95898],"amfiter_warna.webp":["amfiter_warna-ec4c6b8898.webp",229268],"gerhana.sbm":["gerhana-e186a1f555.sbm",1161892],"gerhana_arah.webp":["gerhana_arah-0aef1c2ea6.webp",574486],"gerhana_warna.webp":["gerhana_warna-29ea80f1d8.webp",658278],"kidungbeku.sbm":["kidungbeku-ad332aadee.sbm",748976],"kidungbeku_arah.webp":["kidungbeku_arah-8c36823ba7.webp",445254],"kidungbeku_warna.webp":["kidungbeku_warna-f58e18d136.webp",594564],"kolosal.sbm":["kolosal-21d29638a8.sbm",290392],"kolosal_tinggi.webp":["kolosal_tinggi-bb73749096.webp",82088],"kolosal_warna.webp":["kolosal_warna-a0a07290bc.webp",133920],"pari.sbm":["pari-818c985896.sbm",264680],"pari_tinggi.webp":["pari_tinggi-ddc45ba496.webp",87270],"pari_warna.webp":["pari_warna-764b338e7f.webp",126880],"penelankapal.sbm":["penelankapal-b9a95d89fb.sbm",733876],"penelankapal_arah.webp":["penelankapal_arah-09d6f932fa.webp",469434],"penelankapal_warna.webp":["penelankapal_warna-cfeeb30d0a.webp",394446],"penunggang.sbm":["penunggang-85f1788624.sbm",545316],"penunggang_arah.webp":["penunggang_arah-784eb46394.webp",466136],"penunggang_warna.webp":["penunggang_warna-bd307e1b2b.webp",471742],"raka.sbm":["raka-eba6e6e635.sbm",459464],"raka_arah.webp":["raka_arah-bcbe9e0fe6.webp",436086],"raka_warna.webp":["raka_warna-4ae2eb3580.webp",389468],"sitopeng.sbm":["sitopeng-732c787c91.sbm",989808],"sitopeng_arah.webp":["sitopeng_arah-d1bc37f146.webp",477414],"sitopeng_warna.webp":["sitopeng_warna-dbd1a9e4f5.webp",516520],"topeng.sbm":["topeng-1d073cbc77.sbm",368852],"topeng_arah.webp":["topeng_arah-cf4c7116a7.webp",209260],"topeng_warna.webp":["topeng_warna-1eded44e3d.webp",281328],"ular.sbm":["ular-198a35d680.sbm",291688],"ular_tinggi.webp":["ular_tinggi-6461fbff1b.webp",81352],"ular_warna.webp":["ular_warna-2268382c60.webp",139104],"watumurka.sbm":["watumurka-765ea77d88.sbm",912804],"watumurka_arah.webp":["watumurka_arah-c1e4242e83.webp",613564],"watumurka_warna.webp":["watumurka_warna-598b7bd934.webp",331314],"wulan.sbm":["wulan-653f7fd191.sbm",481168],"wulan_arah.webp":["wulan_arah-291a986c1c.webp",444736],"wulan_warna.webp":["wulan_warna-e090eca321.webp",447808],"wyvern.sbm":["wyvern-7a1f9d76e3.sbm",286704],"wyvern_tinggi.webp":["wyvern_tinggi-f464240369.webp",91538],"wyvern_warna.webp":["wyvern_warna-e7cfa16ec5.webp",164542]};
const WASM = ["sb-1408285acf.wasm",1393249];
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
