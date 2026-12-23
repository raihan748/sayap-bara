# Hasil: seluruh permainan tersambung

23 Desember 2026, cabang `fase-0`. Fase 1 sampai 5 dikerjakan dalam satu gelombang swarm (sepuluh agen Sonnet 5.6) dan satu putaran penyatuan.

![Enam pulau baru](gambar/pulau.jpg)

## Isi

| | Jumlah |
|---|---|
| Pulau | 7 |
| Naga | 24, dengan 6 bentuk tubuh dari Blender |
| Pamungkas | 37 |
| Misi cerita | 42 |
| Bos | 7 |

Ada juga penjinakan naga, evolusi, pusaka, delapan bangunan desa, tugas harian, penjelajahan naga, album, Menara Seribu Sayap, dan Gerhana setelah tamat.

| Jurus | Naga | Bos |
|---|---|---|
| ![](gambar/jurus.jpg) | ![](gambar/naga.jpg) | ![](gambar/bos.jpg) |

## Diuji

- **Cerita bisa ditamatkan.** Robot memainkan 42 misi di tujuh pulau sungguhan sampai tamat: 230 menit waktu permainan, tanpa isi sampingan. Lama bermain orang sungguhan belum diukur.
- Semua 37 jurus dijalankan sampai tuntas di tujuh pulau, dengan dan tanpa musuh.
- 91 uji otomatis lulus.
- Di browser: tujuh pulau, 24 naga, 37 jurus, bos pertama, delapan menu, layar laptop, HP mendatar, dan HP tegak. Klik, papan ketik, simpan, hapus simpanan, dan pindah pulau lewat peta berjalan. Pindah pulau 0,8–1,7 detik.

## Ukuran dan kecepatan

| | Batas | Hasil |
|---|---|---|
| Unduhan pertama | 3 MB | 1,03 MB |
| Menyusul saat diperlukan (tubuh dan potret naga) | | 1,72 MB |
| Modul wasm terkompresi | 1,5 MB | 0,36 MB |
| Desa, Sedang, 1536×1152 | 15 ms | **18,7–20,1 ms, belum memenuhi** |
| Desa, Sedang, 1280×800 | | 14,2–19,6 ms |

Saat diukur laptop diisi daya, tetapi pemutar video dan satu tab permainan lain ikut memakai GPU. Angka bersihnya perlu diukur ulang tanpa keduanya. Dimainkan langsung pada 1280×800, permainan berjalan 56 bingkai per detik dengan resolusi diturunkan otomatis ke 80 %.

Shader medan sempat dua kali lebih lambat karena tabel warna tujuh pulau dibaca per piksel. Sekarang shader dirakit khusus untuk pulau yang sedang dibuka (desa 28 menjadi 14 ms pada 1280×800).

## Belum

- Belum dicoba di HP atau gamepad sungguhan.
- Suara dan gamelan berjalan tanpa galat, tetapi belum pernah didengarkan.
- Bos kedua sampai ketujuh hanya diuji lewat robot, belum dilihat saat bertarung.
- Keseimbangan kesulitan hanya disetel dengan robot.
- Belum dibuat: Pasar Purnama, tantang teman lewat tautan, kartu foto.
- Musuh Pengikat dan serangan Hisap belum menarik pemain. Musuh Penelan belum memadamkan menara.
- Pohon dan awan memakai warna yang sama di semua pulau.
