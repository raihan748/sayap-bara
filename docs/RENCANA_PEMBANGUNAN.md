# Rencana Pembangunan: Sayap Bara, Edisi Rust

Status: disetujui 23 Desember 2026. Fase 0 sedang dikerjakan.

## 1. Titik awal

**Laptop ini:** Intel i3-1215U (8 thread), Intel UHD, RAM 24 GB, sisa disk 14 GB. Rust 1.99.1 (target `windows-gnu`), Node 24, Git, dan Vercel CLI sudah ada. Yang belum ada: target `wasm32-unknown-unknown`, `wasm-bindgen`, `wasm-opt`.

**Beban referensi di laptop ini** (kanvas 1024×768 CSS, waktu diukur sampai GPU selesai):

| Tingkat | Resolusi asli | CPU | CPU + GPU |
|---|---|---|---|
| Rendah | 1024×768 | 2,8 ms | 11 ms |
| Sedang | 1382×1037 | 3,8 ms | 26 ms |
| Tinggi | 1536×1152 | 4,7 ms | 37 ms |

Rincian adegan desa pada tingkat tinggi (29 ms). Angka adalah penghematan bila bagian itu dimatikan:

| Bagian | Hemat |
|---|---|
| Olah gambar akhir | 11,3 ms |
| Bayangan | 3,8 ms |
| Medan | 3,2 ms |
| Kubah langit | 1,8 ms |
| Awan | 0,9 ms |

Puncak saat pamungkas: Bara 46, Beku 44, Fajar 45, Bayu 65, Guntur 224 ms. Angka FPS dari panel browser tidak dipakai karena panel itu membatasi laju saat tersembunyi. Beban pohon juga tidak tercatat karena skrip ukur saya tidak menemukan objeknya.

## 2. Pilihan mesin

| | **A. `glow` + perender sendiri (dipilih)** | B. Bevy 0.20 | C. wgpu 31 |
|---|---|---|---|
| Unduhan wasm terkompresi | Target ≤ 1,5 MB | 4,3–6,6 MB pada proyek yang dilaporkan | Di antara keduanya |
| Kendali biaya GPU | Penuh | Terbatas | Baik |
| Shader referensi | GLSL, bisa dipindah langsung | Ditulis ulang ke WGSL | Ditulis ulang ke WGSL |
| Swarm di laptop ini | Ringan. Uji dengan 3 pustaka inti: 28 detik dari nol, 69 MB | Berat, disk 14 GB berisiko penuh | Sedang |
| Kerugian | Perender, animasi, dan alat dibuat sendiri | Paling sedikit kode dasar | Banyak kode dasar tetap ditulis sendiri |

**Alasan memilih A:** hambatannya GPU, jadi kendali atas tiap bacaan tekstur lebih berharga daripada fitur mesin siap pakai. Shader pamungkas referensi juga sudah terbukti indah dan bisa dipindahkan hampir utuh.

**Mengapa bukan WebGPU:** di Android, dukungan yang terdokumentasi terbatas pada Android 12 ke atas dengan GPU Qualcomm atau ARM. Perangkat sasaran justru sering di luar itu. Lapisan perender dibuat cukup tipis supaya WebGPU bisa ditambahkan nanti.

## 3. Arsitektur

```
sayap-bara/
  crates/
    sb_kontrak   tipe bersama, kejadian, trait           (hanya pengarah)
    sb_isi       data: naga, jurus, musuh, misi, naskah  (tanpa logika)
    sb_sim       terbang, tempur, AI, misi, pertumbuhan  (tanpa web, tanpa GPU)
    sb_dunia     pembangkit pulau, tabrakan, penempatan
    sb_gambar    perender glow, shader, perakit naga, tingkat mutu
    sb_vfx       partikel, panggung pamungkas
    sb_suara     sintesis, pengurut nada
    sb_ui        menu dan papan permainan (HTML/CSS lewat web-sys)
    sb_app       titik masuk wasm, putaran, input, simpanan
  alat/
    blender      skrip Python pembuat model, pengekspor ke .sbm
    bot          menamatkan game tanpa layar
    neraca       menghitung XP, Sisik, durasi
  model/
    sumber       berkas .blend yang bisa disunting tangan
    jadi         berkas .sbm dan tekstur WebP yang diunduh pemain
  web/           index.html, gaya.css, huruf, sw.js, manifest
  vercel.json
```

Arah ketergantungan: semua boleh memakai `sb_kontrak`. `sb_sim` tidak boleh memakai `sb_gambar`, `sb_vfx`, `sb_suara`, `sb_ui`. Saat ini dijaga daftar ketergantungan di `Cargo.toml` tiap crate. Uji otomatisnya dibuat sebelum swarm mulai.

### Kontrak inti

Potongan ini sudah dikompilasi dan lolos 2 uji di laptop ini:

```rust
#[repr(u8)]
pub enum Unsur { Api, Es, Angin, Tanah, Petir, Air, Cahaya, Bayangan }

impl Unsur {
    /// Roda enam unsur; Cahaya dan Bayangan saling melukai.
    pub fn pengali(self, sasaran: Unsur) -> f32 {
        let (a, b) = (self as i32, sasaran as i32);
        if a >= 6 || b >= 6 {
            return if a >= 6 && b >= 6 && a != b { 1.5 } else { 1.0 };
        }
        match (b - a).rem_euclid(6) { 1 => 1.5, 5 => 0.67, _ => 1.0 }
    }
}

pub enum TipeUlti { Sinema, Kendali, Wilayah, Wujud }
pub enum StatusUlti { Jalan, Selesai }

pub struct KonteksUlti<'a> {
    pub waktu: f32,
    pub pemilik: Vec3,
    pub arah: Vec3,
    pub kemudi: Vec2,
    pub sasaran: &'a [Vec3],
    pub vfx: &'a mut Vec<PerintahVfx>,
    /// (indeks sasaran, porsi 0..1 dari anggaran kerusakan jurus)
    pub hantam: &'a mut Vec<(u16, f32)>,
}

pub trait Pamungkas {
    fn tipe(&self) -> TipeUlti;
    fn langkah(&mut self, dt: f32, k: &mut KonteksUlti) -> StatusUlti;
}
```

Karena jurus hanya mengirim `PerintahVfx`, semua 37 jurus diperiksa otomatis di terminal: durasi, total kerusakan, anggaran partikel, dan kilat ≤ 3 per detik.

### Perender

1. **Medan:** satu jaring bertingkat yang mengikuti kamera, tinggi dibaca dari tekstur. 5–6 panggilan gambar untuk seluruh pulau.
2. **Bayangan:** peta cakrawala untuk medan, satu peta bayangan 512 hanya untuk naga. Bayangan rumah dan pohon digambar sebagai noda lembut di tanah.
3. **Langit digambar terakhir** dengan uji kedalaman, supaya piksel yang tertutup medan tidak dihitung.
4. **Tanpa HDR di tingkat rendah dan sedang.** Warna akhir dihitung di shader, kanal alfa menyimpan kekuatan cahaya untuk bloom.
5. **Naga:** 6–9 ribu segitiga, ±63 tulang, satu shader untuk semua.
6. **Anggaran tumpukan partikel** dihitung per bingkai. Kalau luas partikel melewati batas, jumlahnya dikurangi, bukan bingkainya yang tersendat.
7. **Semua shader dan benda jurus disiapkan saat dimuat.** Ini mencegah lonjakan seperti pada Guntur.

### Model dari Blender

Blender 4.2.23 sudah ada di `D:\Blender`. Ia hanya dipakai saat membangun, tidak ikut diunduh pemain.

1. `node alat/model.mjs [nama]` menjalankan Blender tanpa jendela: skrip membuat model, melukis warna dan relief sisik di ruang UV, menghitung bayangan celah, menyimpan `.blend`, lalu mengekspor.
2. `model/sumber/sidik.json` mencatat sidik tiap `.blend`. Kalau isinya berubah berarti ada suntingan tangan, dan alat ini menolak menimpanya. **Belum ada:** mengekspor langsung dari `.blend` yang disunting tangan. Ini tugas Fase 1.
3. Hasilnya `.sbm`: posisi 16 bit, normal 16 bit, warna, UV, dan bobot tulang, ±24 bita per titik. Tanpa pustaka pembaca glTF di dalam wasm.
4. Nama tulang naga dibaca di `sb_gambar/src/gerak.rs`. Model yang kekurangan tulang wajib ditolak saat dimuat. Daftarnya dipindah ke `sb_kontrak` sebelum naga kedua dibuat.

| Model | Batas segitiga (dekat / sedang) | Batas unduhan |
|---|---|---|
| Naga, tiap bentuk tubuh | 9.000 / 3.000 (Bara: 8.280 / 2.404) | 320 KB beserta tekstur (Bara: 304 KB) |
| Pohon, tiap jenis | 400 / 100, lalu gambar tiruan | 200 KB untuk semua jenis satu pulau |
| Rumah, tiap jenis | 1.700 / 420 | 150 KB untuk semua jenis satu pulau |
| Musuh kecil | 1.500 / 500 | 60 KB |
| Bos | 14.000 | 350 KB |

Unduhan pertama hanya memuat Bara dan Arunika, tetap ≤ 3 MB. Model pulau lain diambil saat Gerbang Angin dilewati.

### Batas biaya per tingkat

| | Rendah | Sedang | Tinggi |
|---|---|---|---|
| Contoh perangkat | HP 3 GB, Intel HD lama | Laptop ini, HP 4–6 GB | HP kelas atas, GPU khusus |
| Sasaran | ≥ 30 FPS | 60 FPS | 60 FPS |
| Tinggi gambar | 480–720 | 720–900 | 1080 |
| Segitiga | 120 ribu | 300 ribu | 700 ribu |
| Panggilan gambar | 90 | 150 | 250 |
| Partikel | 600 | 1.500 | 3.000 |
| Olah akhir | Tidak ada, cahaya digambar sebagai papan | Bloom seperempat resolusi | HDR, MSAA, berkas sinar |

Resolusi menyesuaikan sendiri antara 60–100%. Tingkat mutu diuji 3 detik saat layar muat, lalu disimpan.

Pembanding dengan referensi: desa pada tingkat tinggi memakai 1,25 juta segitiga dan 246 panggilan gambar.

## 4. Fase dan gerbang

Tiap fase berakhir dengan versi yang bisa dimainkan.

### Fase 0: Pembuktian (pengarah sendiri)

| Tugas | Selesai jika |
|---|---|
| 0.1 Pasang target wasm, `wasm-bindgen`, `wasm-opt`; `git init`; ruang kerja | Halaman kosong tampil dari `dist/` |
| 0.2 Tulis `sb_kontrak` lengkap | Kompilasi bersih, uji lolos. Tipe musuh, misi, dan simpanan menyusul sebelum swarm mulai |
| 0.3 Rekam lintasan terbang referensi untuk 12 pola kemudi | Berkas acuan tersimpan di `alat/lintasan/` |
| 0.4 Jalur Blender: pohon, rumah, dan Bara | Tampil di game dari berkas `.sbm`, dalam batas segitiga dan unduhan |
| 0.5 Satu adegan: medan Arunika, langit, laut, Bara terbang | Lebih indah dari `03-desa.jpg`, ≤ 15 ms pada 1536×1152 |
| 0.7 Kesan pertama "Seribu Pelita di Fajar" (desain bagian 8) | Layar muat, judul, dan awal terbang menyambung tanpa potongan, desa tetap ≤ 15 ms |
| 0.6 Tautan pratinjau Vercel | Terbuka di HP Anda |

**G0.** Kalau 0.5 gagal, pilihan mesin ditinjau ulang sebelum ada kerja lain yang dibuang.

### Fase 1: Mesin (gelombang swarm 1)

| ID | Subagent | Folder miliknya | Uji selesai |
|---|---|---|---|
| 1A | Perender | `sb_gambar/inti` | 7 adegan uji dalam batas biaya |
| 1B | Pembangkit dunia | `sb_dunia` | Hasil sama untuk benih sama, tanpa lubang tabrakan |
| 1C | Terbang dan kamera | `sb_sim/terbang` | Selisih ≤ 2% dari lintasan rekaman |
| 1D | Tempur dan AI | `sb_sim/tempur` | 14 musuh, 8 reaksi, uji per unsur |
| 1E | Suara | `sb_suara` | 60 bunyi, 1 lagu, tanpa pecah |
| 1F | Antarmuka dan input | `sb_ui`, `sb_app/input` | Sentuh, papan ketik, gamepad, 360 px sampai 1920 px |
| 1G | Model naga | `alat/blender/naga`, `sb_gambar/naga` | 6 bentuk tubuh terbaca dari siluet hitam |

Urutan: 1A, 1B, 1C, 1D bersamaan. Lalu 1E, 1F, 1G.

### Fase 2: Potongan vertikal Arunika

Pengarah membuat contoh emas: Bara lengkap, dan satu pamungkas untuk tiap tipe (Surya Runtuh, Seribu Kunang, Hutan Menelan, Naga Langit). Lalu swarm mengerjakan misi 1–6, Akar Murka, desa, menara, balapan, dan simpanan.

Alasan untuk kembali (desain bagian 14) ikut dibangun di sini, bukan ditempel di akhir: sambutan naga, penjelajahan kandang, telur, Tantangan Harian dasar, Pohon Lentera, layar api unggun, dan bayangan rekor. Semuanya di `sb_sim/kembali`, memakai jam perangkat, dan diuji dengan jam yang dimundurkan, dimajukan, dan berganti zona waktu.

**G1.** Anda dan 5 penguji memainkan ±1 jam. Lolos bila Anda ingin lanjut, dan minimal 3 dari 5 penguji membuka lagi keesokan harinya tanpa disuruh. Kalau tidak, inti permainan diperbaiki dulu.

### Fase 3: Pulau 2–4

Tiga subagent pulau dan satu subagent naga, bekerja bersamaan. Naga ke-4 sampai ke-12, bos pulau 2–4, desa tingkat 2. **G2.**

### Fase 4: Pulau 5–7

Susunan sama. Naga ke-13 sampai ke-24, 12 pamungkas ganda, duel Raka, Sang Gerhana, seluruh adegan cerita. **G3.**

### Fase 5: Akhir permainan dan pemolesan

Menara Seribu Sayap, Gerhana 1–5, Tantangan Harian sulit, Pasar Purnama, Album Lontar lengkap, tantang teman lewat tautan, kartu foto, Nagaraja. Bot menamatkan cerita. Penyeimbangan angka. Aksesibilitas. Pemeriksaan tiap jurus dan tiap pulau berdampingan dengan acuan.

### Fase 6: Rilis

Uji di perangkat asli, lalu deploy produksi setelah Anda mengizinkan. **G4.**

## 5. Swarm

- **Maksimal 4 subagent yang mengompilasi bersamaan.** Subagent penulis data dan naskah boleh menambah 2.
- Tiap subagent di worktree dan folder `target` sendiri. Sebelum tiap gelombang, sisa disk harus ≥ 6 GB. Worktree yang sudah digabung dibersihkan.
- Subagent hanya menguji crate miliknya. Uji menyeluruh dijalankan pengarah, dipecah per crate supaya bisa berjalan bersamaan.
- Tiap gelombang: tulis brief, kerjakan, uji, tinjau kode, lihat gambar, gabung satu per satu.
- Subagent gagal dua kali pada hal yang sama: pengarah mengambil alih, tidak diulang ketiga kalinya.
- Swarm sebesar ini memakan kuota besar. Karena itu ada jeda di tiap gerbang.

## 6. Templat brief subagent

```
TUJUAN      satu kalimat, dilihat dari sisi pemain
BACA DULU   sb_kontrak, contoh emas <berkas>, DESAIN_GAME bagian <n>
MILIKMU     folder yang boleh ditulis. Selain itu hanya baca.
BUATLAH     daftar hasil, dengan angka
BATAS       segitiga, panggilan gambar, partikel, ms, ukuran wasm
SELESAI     perintah uji yang harus lolos + adegan ?adegan=<nama> yang harus tampil
JANGAN      ubah kontrak, tambah pustaka, sentuh folder lain, pakai unwrap di putaran utama
BUNTU       berhenti, tulis apa yang dicoba dan perubahan kontrak yang diperlukan
LAPOR       ≤ 200 kata: hasil uji apa adanya, yang belum selesai, yang diragukan
```

Contoh terisi, tugas jurus Kilat:

```
TUJUAN      Pemain merasa waktu berhenti, lalu semua musuh tumbang dalam satu garis cahaya.
BACA DULU   sb_kontrak/ulti.rs, contoh emas sb_vfx/jurus/suluh.rs, DESAIN_GAME bagian 3.5 dan 3.7
MILIKMU     sb_vfx/jurus/kilat.rs, sb_isi/jurus/kilat.ron
BUATLAH     tipe Kendali, 3 tingkat, fase tandai 3 detik (waktu 10%), tebas 0,6 detik, sisa 1,2 detik
BATAS       ≤ 900 partikel, puncak ≤ 22 ms di laptop ini, kilat layar ≤ 2 kali
SELESAI     cargo test -p sb_vfx kilat ; ?adegan=jurus-kilat pada 3 tingkat mutu
```

## 7. Pengujian

| Jenis | Yang dibuktikan |
|---|---|
| Uji unit per crate | Rumus, reaksi, simpanan versi lama tetap terbaca |
| Uji lintasan | Rasa terbang setara referensi |
| **Bot penamat** | Cerita dari awal sampai akhir bisa diselesaikan, tidak ada misi buntu |
| Neraca | Level pemain jalur cerita tidak pernah di bawah level musuh saat masuk pulau, Sisik cukup |
| Pemeriksa jurus | 37 jurus: durasi, kerusakan, partikel, frekuensi kilat |
| Adegan uji `?adegan=` | Gambar tiap naga, jurus, dan pulau untuk dibandingkan |
| Pengukur `?ukur=` | Waktu per bingkai dengan cara yang sama seperti bagian 1 |
| Pemeriksa model | Batas segitiga, tulang sah, bobot berjumlah 1, ukuran unduhan |
| Sistem kembali | Absen seminggu tidak menghilangkan apa pun, jam yang diubah tidak merusak simpanan |
| Perangkat asli | Minimal satu HP Android kelas bawah milik Anda |

Bot membuktikan game bisa ditamatkan, bukan bahwa game itu seru. Rasa seru hanya bisa dinilai manusia, dan itu gunanya G1.

### Batas lulus rilis

- Desa ≤ 15 ms dan puncak jurus ≤ 22 ms di laptop ini pada 1536×1152.
- HP kelas bawah ≥ 30 FPS selama 15 menit tanpa turun karena panas.
- Unduhan pertama ≤ 3 MB. Siap main ≤ 4 detik di laptop ini, ≤ 12 detik di HP kelas bawah.
- Memori ≤ 250 MB. Tidak ada kesalahan di konsol selama bot berjalan.

## 8. Vercel

- Rakit di laptop menjadi `dist/`, lalu kirim sebagai situs statis. Vercel tidak perlu memasang Rust.
- `.wasm` ada di daftar jenis berkas yang dikompres otomatis oleh Vercel. Ukuran unduhan nyata tetap diperiksa setelah deploy.
- `dist/` ikut disimpan di git. Vercel terhubung ke repo GitHub dan, menurut `vercel.json` di akar, menyajikan `dist/` tanpa merakit apa pun. Sebelum mengirim, selalu rakit rilis penuh dengan `node alat/rakit.mjs`; hasil `--cepat` jangan disimpan.
- Server lokal `alat/sajikan.mjs` memakai aturan keamanan dari berkas yang sama, jadi pelanggaran ketahuan sebelum diunggah.
- `wasm-opt` hanya boleh memakai fitur WebAssembly yang didukung luas. `--all-features` pernah menghasilkan berkas yang ditolak browser; perakit sekarang memeriksanya.
- `wasm-opt` kadang memperbesar hasil terkompresi, jadi keduanya dibandingkan sebelum dipilih.
- Berkas bernama sidik (`app-3f9a.wasm`) disimpan browser selamanya, `index.html` selalu diperiksa ulang.

```json
{
  "headers": [
    { "source": "/aset/(.*)", "headers": [
      { "key": "Cache-Control", "value": "public, max-age=31536000, immutable" } ] },
    { "source": "/(.*)", "headers": [
      { "key": "Content-Security-Policy", "value": "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; frame-ancestors 'self'; base-uri 'none'; form-action 'none'" },
      { "key": "X-Content-Type-Options", "value": "nosniff" } ] }
  ]
}
```

**Paket Hobby:** 100 GB per bulan, cukup untuk ±33.000 kunjungan pertama pada 3 MB. Paket ini **hanya untuk pemakaian pribadi nonkomersial**. Kalau game ini akan memakai iklan, donasi, atau penjualan, perlu paket Pro.

## 9. Risiko

| Risiko | Tanda awal | Tindakan |
|---|---|---|
| Isi banyak tetapi hambar | G1 terasa biasa | Berhenti menambah isi, perbaiki 30 detik inti |
| 24 naga terasa mirip | Siluet hitam tertukar | Gabung atau buang. 18 naga kuat lebih baik daripada 24 kembar |
| Hasil swarm tidak seragam | Gaya jurus berbeda-beda | Contoh emas lebih banyak, satu peninjau untuk semua jurus |
| HP panas lalu melambat | FPS turun setelah 10 menit | Batasi 30 FPS di tingkat rendah |
| Simpanan hilang di Safari | Situs tidak dibuka 7 hari | Ekspor berkas, ajakan pasang ke layar utama |
| Model Blender membengkakkan unduhan | Batas di bagian 3 terlewati | Pakai ulang satu tubuh untuk beberapa naga, kecilkan tekstur sebelum mengurangi bentuk |
| Pemain tidak kembali | Kurang dari 3 dari 5 penguji G1 | Perbaiki terbang dan tempur dulu, jangan menambah hadiah |
| Disk penuh | Sisa < 6 GB | Bersihkan worktree, kurangi subagent |
| Rancangan 29 jam meleset | Misi pertama jauh dari 9,5 menit | Hitung ulang di G1 sebelum enam pulau dibuat |

## 10. Sumber

- Vercel: [paket Hobby](https://vercel.com/docs/plans/hobby), [batas](https://vercel.com/docs/limits), [kompresi](https://vercel.com/docs/compression)
- WebGPU: [web.dev](https://web.dev/blog/webgpu-supported-major-browsers), [status implementasi](https://github.com/gpuweb/gpuweb/wiki/Implementation-Status)
- Ukuran Bevy: [vizij-rs](https://github.com/vizij-ai/vizij-rs/pull/227), [rise-of-empires](https://github.com/Nikolay-Pomytkin/rise-of-empires/pull/84), [Extreme Bevy](https://johanhelsing.studio/posts/extreme-bevy)
- `wasm-opt` dan unduhan: [DEV Community](https://dev.to/revobill/wasm-opt-made-our-webassembly-module-smaller-and-the-download-bigger-48jg)
- Penghapusan simpanan Safari: [WebKit](https://webkit.org/?p=14403)
- Versi pustaka diperiksa dengan `cargo search` pada 23 Desember 2026: glow 0.18.0, glam 0.34.4, hecs 0.11.4, wasm-bindgen 0.2.130
