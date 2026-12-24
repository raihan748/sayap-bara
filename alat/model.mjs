// Membuat model dengan Blender tanpa jendela.
//   node alat/model.mjs              semua model
//   node alat/model.mjs pohon rumah  hanya yang disebut
//   node alat/model.mjs bara --timpa  buang suntingan tangan pada bara.blend
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const alat = dirname(fileURLToPath(import.meta.url));
const blender = process.env.BLENDER || 'D:/Blender/blender-4.2.23-windows-x64/blender.exe';
if (!existsSync(blender)) { console.error(`Blender tidak ada di ${blender}. Atur variabel BLENDER.`); process.exit(1); }
const timpa = process.argv.includes('--timpa'), minta = process.argv.slice(2).filter(a => !a.startsWith('--'));
const nama = minta.length ? minta : ['pohon', 'rumah', 'bara', 'wyvern', 'ular', 'amfiter', 'kolosal', 'pari', 'akarmurka', 'watumurka', 'penelankapal', 'kidungbeku', 'wulan', 'raka', 'penunggang', 'gerhana', 'sitopeng', 'topeng'];

// Sidik tiap .blend buatan skrip. Kalau isinya berbeda, seseorang menyuntingnya dengan tangan: jangan ditimpa.
const sumber = join(dirname(alat), 'model/sumber'), buku = join(sumber, 'sidik.json');
const sidik = n => createHash('sha256').update(readFileSync(join(sumber, n + '.blend'))).digest('hex').slice(0, 16);
const catatan = existsSync(buku) ? JSON.parse(readFileSync(buku, 'utf8')) : {};
const disunting = nama.filter(n => existsSync(join(sumber, n + '.blend')) && catatan[n] && catatan[n] !== sidik(n));
if (disunting.length && !timpa) {
  console.error(`Disunting dengan tangan, tidak ditimpa: ${disunting.map(n => n + '.blend').join(', ')}. Tambahkan --timpa untuk membuang suntingannya.`);
  process.exit(2);
}
const jalan = n => new Promise(ok => {
  const t = Date.now(), p = spawn(blender, ['-b', '--factory-startup', '--python-exit-code', '3', '-P', join(alat, 'blender', n + '.py')], { env: { ...process.env, PYTHONDONTWRITEBYTECODE: '1' } });
  let isi = ''; for (const s of [p.stdout, p.stderr]) s.on('data', d => isi += d);
  p.on('close', kode => {
    // Blender ramai sekali; tampilkan hanya baris milik skrip dan galat
    const baris = isi.split(/\r?\n/).filter(b => /^ {2}\S| {2}->|Error|Traceback|File "/.test(b) && !/Fra:|Saved:/.test(b));
    console.log(`${n}: ${kode ? 'GAGAL' : 'jadi'} dalam ${((Date.now() - t) / 1000).toFixed(0)} detik\n${baris.join('\n')}`); ok(kode);
  });
});
const kode = await Promise.all(nama.map(jalan));
nama.forEach((n, i) => { if (!kode[i]) catatan[n] = sidik(n); });
writeFileSync(buku, JSON.stringify(catatan, null, 2) + '\n');
process.exit(kode.some(Boolean) ? 1 : 0);
