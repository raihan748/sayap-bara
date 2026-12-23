// Membuat model dengan Blender tanpa jendela.
//   node alat/model.mjs              semua model
//   node alat/model.mjs pohon rumah  hanya yang disebut
import { spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const alat = dirname(fileURLToPath(import.meta.url));
const blender = process.env.BLENDER || 'D:/Blender/blender-4.2.23-windows-x64/blender.exe';
if (!existsSync(blender)) { console.error(`Blender tidak ada di ${blender}. Atur variabel BLENDER.`); process.exit(1); }
const nama = process.argv.slice(2).length ? process.argv.slice(2) : ['pohon', 'rumah', 'bara'];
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
process.exit(kode.some(Boolean) ? 1 : 0);
