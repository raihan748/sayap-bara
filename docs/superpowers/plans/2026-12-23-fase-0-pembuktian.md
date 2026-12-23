# Fase 0: Pembuktian — Rencana Kerja

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Satu adegan yang bisa diterbangi di browser (Bara di atas Pulau Arunika) untuk membuktikan bahwa Rust + WebGL2 lebih indah dan lebih ringan daripada referensi.

**Architecture:** Simulasi (`sb_sim`) dan pembangkit pulau (`sb_dunia`) murni Rust tanpa browser. `sb_gambar` menggambar lewat `glow`. `sb_app` menyatukan semuanya sebagai wasm. Pohon, rumah, dan Bara dibuat di Blender dan diunduh sebagai `.sbm`. Medan, langit, laut, awan, dan bayangan dibuat kode saat dimuat.

**Tech Stack:** Rust 1.99 edisi 2024, glow 0.18, glam 0.34, wasm-bindgen 0.2.130, web-sys 0.3, GLSL ES 3.00, binaryen (`wasm-opt`) lewat npm, Node 24 untuk skrip perakit, Blender 4.2.23 (`D:\Blender`) untuk model.

**Spec:** `docs/DESAIN_GAME.md`, `docs/RENCANA_PEMBANGUNAN.md` (Fase 0), `MASTER_PROMPT.md`

**Pelaksana:** pengarah sendiri, tanpa swarm.

## Global Constraints

- Desa Arunika pada 1536×1152 di laptop ini ≤ 15 ms per bingkai, diukur dengan `readPixels` seperti pada referensi (29 ms).
- Lebih indah dari `docs/acuan/03-desa.jpg` saat dibandingkan dari sudut yang mirip.
- `sb_sim` dan `sb_dunia` tidak boleh bergantung pada `glow`, `web-sys`, atau `sb_gambar`.
- Unduhan pertama ≤ 3 MB terkompresi, wasm ≤ 1,5 MB brotli. Siap main ≤ 4 detik di laptop ini.
- Satu utas, tanpa SharedArrayBuffer. WebGL2 adalah dasar.
- Peta 4096×4096 m, sel 4 m.
- Batas tingkat Sedang: ≤ 300 ribu segitiga, ≤ 150 panggilan gambar.
- Tidak ada `unwrap` di putaran utama. Tidak ada aset dari luar. Tidak ada deploy tanpa izin.
- Batas model ada di RENCANA_PEMBANGUNAN bagian 3: Bara ≤ 9.000 segitiga dan 250 KB, pohon ≤ 200 KB, rumah ≤ 150 KB.

## Review Focus

1. **Tab ditinggal lalu dibuka lagi:** selisih waktu bisa puluhan detik. Naga tidak boleh menembus gunung. `dt` dipotong 1/20 detik (uji di Tugas 4).
2. **WebGL2 tidak ada atau konteks hilang:** pemain melihat pesan yang jelas, bukan layar hitam (periksa di Tugas 8).
3. **Layar HP tegak, 360 px:** tombol dan tongkat tetap terjangkau, sudut pandang melebar (Tugas 8).
4. **Jari terangkat di luar kanvas atau jendela kehilangan fokus:** masukan kembali nol, naga tidak berputar terus (Tugas 8).
5. **Terbang ke tepi peta:** angin mendorong balik dan pembacaan tinggi di luar peta tidak panik (uji di Tugas 5).

## Peta berkas

```
Cargo.toml                         ruang kerja, profil rilis
crates/sb_kontrak/src/             lib, hitung, acak, derau, unsur, masukan, medan, kejadian, naga, ulti
crates/sb_sim/src/                 lib, terbang, kamera
crates/sb_sim/tests/lintasan.rs    cocokkan dengan rekaman referensi
crates/sb_dunia/src/               lib, arunika, panggang, sebar, desa
crates/sb_gambar/src/              gl, bentuk, kanvas, suasana, medan, langit, laut, awan, pohon, rumah, naga/, pasca, pelukis
crates/sb_gambar/src/glsl/         shader
crates/sb_app/src/                 lib (muat dan putaran), masukan, papan
alat/lintasan/                     rekam.mjs, lintasan.json
alat/blender/                      umum.py (ekspor .sbm), pohon.py, rumah.py, bara.py
alat/model.mjs                     menjalankan Blender tanpa jendela
model/sumber/, model/jadi/         .blend yang bisa disunting, .sbm dan WebP untuk pemain
alat/rakit.mjs                     cargo -> wasm-bindgen -> wasm-opt -> dist/
web/                               index.html, gaya.css, huruf/
vercel.json
```

---

### Task 1: Alat, Git, dan halaman kosong

**Files:** Create `Cargo.toml`, `.gitignore`, `crates/sb_app/`, `alat/rakit.mjs`, `alat/package.json`, `web/index.html`, `web/gaya.css`

**Interfaces:** Produces: `node alat/rakit.mjs [--cepat]` menghasilkan `dist/index.html`, `dist/aset/sb-<sidik>.js`, `dist/aset/sb-<sidik>.wasm`, lalu mencetak ukuran mentah dan brotli.

- [ ] `rustup target add wasm32-unknown-unknown`, `cargo install wasm-bindgen-cli --version 0.2.130`, `npm i binaryen` di `alat/`
- [ ] `git init -b main`, commit dokumen, lalu cabang `fase-0`
- [ ] `sb_app` membersihkan kanvas ke satu warna. Jalankan perakit, buka `dist/`, warna tampil dan konsol bersih
- [ ] Commit

### Task 2: Kontrak bersama

**Files:** Create `crates/sb_kontrak/src/*.rs` (uji di dalam berkas)

**Interfaces:** Produces:
- `hitung::{jepit, halus, campur, redam, beda_sudut}`: `halus(a,b,x)` = smoothstep yang juga menerima a > b; `redam(a,b,k,dt)` = `a+(b-a)*(1-exp(-k*dt))`
- `Acak::baru(u32)`, `.f() -> f32` (mulberry32, urutan sama dengan referensi), `hash2(i32,i32) -> f32`
- `Derau::baru(u32)`, `.d2(x,y)`, `.fbm(x,y,okt)`, `.kikis(x,y,okt)`, `.punggung(x,y,okt)`
- `Unsur::pengali`, `TipeUlti`, `StatusUlti`, `PerintahVfx`, `KonteksUlti`, `trait Pamungkas`
- `Masukan { x, y, lihat_x, lihat_y: f32, kepak, tukik, sembur, rem, belakang: bool }`
- `trait Medan { fn tanah(&self,x:f32,z:f32)->f32; fn lantai(&self,x:f32,z:f32,y:f32)->Lantai; fn arus_naik(&self)->&[ArusNaik]; fn batas(&self)->Batas }`
- `SifatNaga { laju, belok, angkat, stamina, nyawa }`, `PoseNaga`, `enum Kejadian`

- [ ] Uji: roda unsur (kuat terhadap satu, lemah terhadap satu); `Acak::baru(7341)` menghasilkan tiga angka pertama yang sama dengan `G.rng(7341)` dari Node; `halus(1.0,0.8,0.9) == 0.5`; `Derau` terbatas di −1,5..1,5
- [ ] Tulis, lolos, commit

### Task 3: Rekaman lintasan referensi

**Files:** Create `alat/lintasan/rekam.mjs`, `alat/lintasan/lintasan.json`

**Interfaces:** Produces JSON `{ medan, pola: [{ nama, masukan: [{sampai, x, y, kepak, tukik, rem}], mulai: {...}, titik: [[t,x,y,z,yaw,pitch,laju,stamina]] }] }`, langkah 1/60 detik, satu titik tiap 0,25 detik.

- [ ] Skrip mengambil modul `00-util.js` dan `40-player.js` langsung dari `Sayap Bara.html`, menjalankannya di Node dengan three 0.149, mengganti `G.ground` dengan `22+34*sin(x/210)*cos(z/170)`
- [ ] 12 pola: lurus, tanjak, tukik-lalu-tarik, belok kanan, belok kiri menanjak, kepak terus sampai lelah, rem, meluncur rendah di laut, menyongsong bukit, zigzag, putar menghindar, arus naik
- [ ] Commit

### Task 4: Terbang dan kamera

**Files:** Create `crates/sb_sim/src/{lib,terbang,kamera}.rs`, `crates/sb_sim/tests/lintasan.rs`

**Interfaces:** Produces `Penerbang::baru(SifatNaga)`, `.taruh(pos, yaw)`, `.langkah(dt, &Masukan, &dyn Medan, &mut Vec<Kejadian>)`, `.pose() -> PoseNaga`, `.putaran() -> Quat`; `Kamera::langkah(dt, &Penerbang, &Masukan, &dyn Medan, aspek)`, `.lihat() -> Mat4`, `.pos`, `.fov`

- [ ] Uji lintasan: tiap pola, selisih posisi ≤ 2% dari jarak tempuh, laju ≤ 2%
- [ ] Uji: `langkah(dt = 30.0)` diperlakukan sebagai 1/20 detik; masukan NaN tidak merusak posisi
- [ ] Tulis, lolos, commit

### Task 5: Pulau Arunika

**Files:** Create `crates/sb_dunia/src/*.rs`

**Interfaces:** Produces `Pembangun::baru(benih)`, `.langkah() -> Kemajuan { Jalan(f32), Selesai }`, `.jadi() -> Pulau`; `Pulau { n: 1024, sel: 4.0, tinggi: Vec<f32>, normal: Vec<u8>, corak: Vec<u8>, bahan: Vec<u8>, surya: Vec<u8>, pohon: Vec<Pohon>, rumah: Vec<Rumah> }`, `impl Medan for Pulau`

- `normal` = RGBA8: nx, nz, lubang cahaya, basah. `bahan` = RGBA8: batu, tanah/pasir, lantai hutan, sawah (sisanya rumput). `surya` = RG8: jam matahari mulai dan berhenti menyinari titik itu, termasuk bayangan pohon dan rumah.
- `surya` dihitung dengan sapuan tinggi bayangan untuk 14 posisi matahari di tiap paruh hari, bukan dengan menembak sinar per titik.

- [ ] Uji: benih sama hasilnya identik; tepi peta seluruhnya di bawah laut; desa rata (beda tinggi ≤ 3 m dalam radius 90 m); `tanah(1e6,-1e6)` tidak panik; tidak ada pohon di laut, sungai, atau alun-alun desa; di puncak tertinggi `surya` mulai lebih awal daripada di lembah sisi baratnya
- [ ] Tulis, lolos, commit

### Task 6: Medan, langit, laut, awan, pohon, rumah

**Files:** Create `crates/sb_gambar/src/{gl,bentuk,kanvas,suasana,medan,langit,laut,awan,pohon,rumah,pasca,pelukis}.rs` dan `glsl/`

**Interfaces:** Produces `Pelukis::baru(Rc<glow::Context>, mutu: Mutu)`, `.siapkan_pulau(&Pulau)`, `.ukuran(w,h)`, `.gambar(&Adegan)`; `Adegan { waktu, jam, lihat, pos_kamera, fov, naga: &[KeadaanNaga], .. }`; `Suasana::pada(jam) -> Suasana`

- Medan: petak 16×16 sel berinstans dalam pohon empat, tinggi dari tekstur R32F lewat `texelFetch`, satu panggilan gambar, peralihan halus antartingkat.
- Kanal alfa kanvas = kekuatan cahaya untuk bloom. Langit digambar sesudah benda padat.
- Pohon dan rumah: model Blender (`alat/blender/pohon.py`, `rumah.py`), dibaca `sb_gambar::model::Model::baca(&[u8]) -> Result<Model, String>`. Gambar tiruan pohon jauh dipanggang GPU dari model yang sama. Awan: atlas dipanggang GPU sekali saat dimuat.

- [ ] Uji inti tanpa GPU: pohon empat menutup seluruh peta tanpa tumpang tindih; `Suasana::pada` sinambung di jam 0 dan 1
- [ ] Gambar di browser pada jam 7, 12, 17, dan 22. Konsol tanpa galat GL
- [ ] Commit tiap bagian yang tampil benar

### Task 7: Bara

**Files:** Create `crates/sb_gambar/src/naga/{mod,rancangan,rangka,badan,sayap,gerak,penunggang}.rs`

**Interfaces:** Consumes `PoseNaga`. Produces `RancanganNaga` (data warna, motif, tanduk, ekor, ukuran), `NagaGpu::baru(gl, &RancanganNaga)`, `Gerak::langkah(dt, &PoseNaga) -> &[Mat4]`

- Badan dan sayap dibuat di Blender (`alat/blender/bara.py`) mengikuti ukuran rangka referensi, rinciannya dipanggang ke peta normal. Irama kepak dipindahkan dari referensi. Yang baru: sayap tembus cahaya, motif batik di kanal alfa yang menyala mengikuti `daya: f32` (0..1), bayangan naga di tanah dan di tubuhnya sendiri.

- [ ] Uji: berkas `.sbm` rusak atau terpotong ditolak dengan pesan, bukan panik
- [ ] Uji: bobot tiap titik berjumlah 1; indeks tulang sah; tidak ada NaN setelah 600 langkah pose acak
- [ ] Bandingkan berdampingan dengan `01-judul.jpg`, commit

### Task 8: Aplikasi yang bisa dimainkan

**Files:** Modify `crates/sb_app/src/*`, `web/*`

**Interfaces:** Produces URL `?adegan=desa|judul|sungai|puncak`, `?mutu=1|2|3`, dan fungsi JS `sb_ukur(adegan, mutu, w, h) -> string JSON { cpu, total, puncak, segitiga, panggilan }`

- [ ] Layar muat dengan kemajuan nyata, papan laju dan tinggi, tongkat dan tombol sentuh, papan ketik, mouse, gamepad
- [ ] Pesan untuk WebGL2 tidak ada dan konteks hilang. `blur` mengosongkan masukan
- [ ] Resolusi menyesuaikan antara 60–100%
- [ ] Periksa 360×740, 740×360, dan 1280×800. Commit

### Task 9: Pengukuran dan paket

**Files:** Create `vercel.json`, `docs/hasil/fase-0.md`, `docs/hasil/*.jpg`

- [ ] `sb_ukur` untuk empat adegan pada 1536×1152, median 25 bingkai, dibandingkan dengan referensi
- [ ] Ukur unduhan brotli dan waktu sampai siap main
- [ ] Pasangan gambar edisi ini dan referensi dari sudut yang mirip
- [ ] Laporkan apa adanya, termasuk yang tidak tercapai. Minta izin sebelum tautan pratinjau Vercel dibuat (syarat terakhir G0)
