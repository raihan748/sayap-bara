// Merekam rasa terbang referensi.
// Modul fisika diambil langsung dari "Sayap Bara.html" dan dijalankan apa adanya di Node,
// di atas medan rumus supaya edisi Rust bisa diuji pada medan yang persis sama.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as THREE from 'three';

const sini = dirname(fileURLToPath(import.meta.url));
const html = readFileSync(join(sini, '../../Sayap Bara.html'), 'utf8');
const modul = nama => { const a = html.indexOf(`// ${nama}`), b = html.indexOf('</script>', a); if (a < 0) throw new Error(nama); return html.slice(html.indexOf('\n', a), b).replace(/\}\);\s*$/, ''); };

globalThis.window = globalThis;
globalThis.THREE = { ...THREE };
new Function(modul('00-util.js'))();
const G = globalThis.G;
G.PLACE = { kawah: { x: 1e7, z: 1e7, lava: 300 } };
G.ground = (x, z) => 22 + 34 * Math.sin(x / 210) * Math.cos(z / 170);
new Function(modul('40-player.js'))();

const D = { speed: 1, turn: 1, lift: 1, stam: 1, hp: 1, bulk: 1 };
const buat = () => {
  const p = Object.create(G.Player.prototype), V = G.V;
  Object.assign(p, { pos: V(), vel: V(), yaw: 0, pitch: 0, roll: 0, yawRate: 0, speed: 40, mode: 'fly', fwd: V(0, 0, 1), up: V(0, 1, 0), stam: 100, hp: 100, en: 100, maxHp: 100, maxStam: 100, inv: 0, hurtT: 99, spin: 0, spinDir: 1, spinCd: 0, shake: 0, flapT: 0, air: 0, skim: 0, landT: 0, gs: 0, tired: false, load: 0, ctrl: 1, D, vs: 1, lv: { laju: 0, stamina: 0, nyawa: 0 } });
  p.place = () => { const rT = p.mode === 'ground' ? 0 : G.clamp(-p.yawRate / 1.25, -1, 1) * 1.02; p.roll = G.damp(p.roll, rT, 5, DT); };
  return p;
};

const DT = 1 / 60, I = (o = {}) => ({ x: 0, y: 0, flap: false, dive: false, brake: false, ...o });
// tiap pola: titik mulai dan daftar [sampai detik, masukan]
const POLA = [
  { nama: 'lurus', mulai: [0, 120, 0, 0], m: [[10, I()]] },
  { nama: 'tanjak', mulai: [0, 80, 0, .4], m: [[6, I({ y: 1 })], [10, I()]] },
  { nama: 'tukik-tarik', mulai: [100, 420, -200, 1], m: [[4, I({ dive: true })], [8, I({ y: 1 })], [12, I()]] },
  { nama: 'belok-kanan', mulai: [0, 150, 0, 0], m: [[8, I({ x: 1 })], [10, I()]] },
  { nama: 'belok-kiri-naik', mulai: [0, 150, 0, 2], m: [[8, I({ x: -.6, y: .5 })], [10, I()]] },
  { nama: 'kepak-sampai-lelah', mulai: [0, 150, 0, -1], m: [[12, I({ y: .4, flap: true })], [15, I()]] },
  { nama: 'rem', mulai: [0, 200, 0, 0], m: [[5, I({ brake: true })], [10, I({ x: .3 })]] },
  { nama: 'laut-rendah', mulai: [-330, 12, -140, 0], m: [[10, I({ y: -.25 })]] },
  { nama: 'benturan-tebing', mulai: [330, 14, 0, 0], m: [[10, I({ y: -.25 })]] },
  { nama: 'songsong-bukit', mulai: [330, 30, -500, 0], m: [[12, I({ y: -.1 })]] },
  { nama: 'zigzag', mulai: [0, 160, 0, 0], m: [[2, I({ x: 1 })], [4, I({ x: -1 })], [6, I({ x: 1, y: .5 })], [8, I({ x: -1, y: -.5 })], [10, I()]] },
  { nama: 'putar-menghindar', mulai: [0, 160, 0, 0], putar: [[1, 1], [4, -1]], m: [[7, I()]] },
  { nama: 'arus-naik', mulai: [0, 90, -160, 0], arus: { x: 0, z: 0, r: 70, y0: 0, y1: 400, v: 24 }, m: [[10, I({ x: .12 })]] },
];
const b = v => +v.toFixed(4);
const pola = POLA.map(q => {
  G.updrafts.length = 0; G.U.uTime.value = 1; if (q.arus) G.updrafts.push(q.arus);
  const p = buat(); p.pos.set(q.mulai[0], q.mulai[1], q.mulai[2]); p.yaw = q.mulai[3]; p.fwd.set(Math.sin(p.yaw), 0, Math.cos(p.yaw)); p.vel.copy(p.fwd).multiplyScalar(40);
  const T = q.m.at(-1)[0], N = Math.round(T / DT), titik = []; const cat = i => titik.push([b(i * DT), b(p.pos.x), b(p.pos.y), b(p.pos.z), b(p.yaw), b(p.pitch), b(p.speed), b(p.stam)]);
  cat(0);
  for (let i = 0; i < N; i++) {
    const t = i * DT, inp = q.m.find(s => t < s[0] - 1e-9)?.[1] ?? q.m.at(-1)[1];
    for (const [w, a] of q.putar || []) if (Math.round(w / DT) === i) p.dodge(a);
    G.U.uTime.value += DT; p.update(DT, { ...inp }); if ((i + 1) % 15 === 0) cat(i + 1);
  }
  if (p.mode !== 'fly') console.log('perhatikan:', q.nama, 'berakhir dalam keadaan', p.mode);
  return { nama: q.nama, mulai: q.mulai, arus: q.arus ? Object.values(q.arus) : null, putar: q.putar || [], masukan: q.m.map(([s, m]) => [s, m.x, m.y, m.flap, m.dive, m.brake]), titik };
});
writeFileSync(join(sini, 'lintasan.json'), '{"medan":"22+34*sin(x/210)*cos(z/170)","langkah":0.016666666666666666,"pola":[\n' + pola.map(p => JSON.stringify(p)).join(',\n') + '\n]}\n');
for (const p of pola) { const a = p.titik.at(-1); console.log(p.nama.padEnd(20), 'akhir', a.slice(1, 4).map(v => v.toFixed(1)).join(', '), ' laju', a[6].toFixed(1), ' stamina', a[7].toFixed(0)); }
