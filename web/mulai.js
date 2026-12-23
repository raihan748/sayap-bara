// Memuat modul Rust dan model, lalu menyerahkan semuanya ke permainan.
import init, * as sb from './sb.js';

const ASET = /*ASET*/{};
const WASM = /*WASM*/[];
const alamat = f => new URL(f, import.meta.url);

let selesai = 0;
const total = WASM[1] + Object.values(ASET).reduce((a, [, n]) => a + n, 0);

/** Unduh sambil melaporkan kemajuan. */
async function ambil([berkas, ukuran]) {
  const r = await fetch(alamat(berkas));
  if (!r.ok) throw new Error(`${berkas} gagal diunduh (${r.status})`);
  const baca = r.body.getReader(), potong = [];
  let n = 0;
  for (;;) {
    const { done, value } = await baca.read();
    if (done) break;
    potong.push(value); n += value.length; selesai += value.length;
    document.documentElement.style.setProperty('--unduh', Math.min(1, selesai / total));
  }
  if (n !== ukuran) throw new Error(`${berkas} terpotong di tengah jalan`);
  return new Blob(potong);
}

const [wasm, ...isi] = await Promise.all([ambil(WASM), ...Object.values(ASET).map(ambil)]);
await init({ module_or_path: await wasm.arrayBuffer() });
sb.mulai();
for (const [k, nama] of Object.keys(ASET).entries()) {
  if (nama.endsWith('.sbm')) sb.pasang_model(nama.slice(0, -4), new Uint8Array(await isi[k].arrayBuffer()));
  else sb.pasang_gambar(nama.slice(0, -5), await createImageBitmap(isi[k], { premultiplyAlpha: 'none', colorSpaceConversion: 'none' }));
}
window.sb = sb;
