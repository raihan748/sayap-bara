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
| Bos | 8 |

Ada juga penjinakan naga, evolusi, pusaka, delapan bangunan desa, tugas harian, penjelajahan naga, album, Menara Seribu Sayap, dan Gerhana setelah tamat.

| Jurus | Naga | Bos |
|---|---|---|
| ![](gambar/jurus.jpg) | ![](gambar/naga.jpg) | ![](gambar/bos.jpg) |

## Bos dan tokoh dari Blender

Empat bos (Akar Murka, Watu Murka, Penelan Kapal, Kidung Beku), Raka, Nenek Wulan, dan penunggang naga dipahat di Blender lewat skrip di `alat/blender/`, lengkap dengan rangka 17 sampai 60 tulang dan tiga rekaman gerak: diam, menyerang, meraung.

![Empat bos, penunggang, Raka, Nenek Wulan, dan satu jurus](gambar/tokoh.jpg)

- Gerak bos mengikuti serangannya: ancang-ancang selesai tepat saat tanda bahayanya habis.
- Penunggang ikut condong, menunjuk saat naganya menyembur, dan mengepalkan tangan ke langit saat pamungkasnya penuh.
- Bos yang dihujani api tetap terbaca bentuknya. Dulu ia berubah putih polos.
- Model baru diunduh saat pertama diperlukan. Selama belum tiba, permainan memakai bentuk lama.
- HP dan perangkat bermemori kecil memakai tekstur setengah ukuran.

Geni Ulo, Kala Gelap, dan Raka bertarung sebagai naga, jadi memakai tubuh naga dari Blender yang sudah ada.

### Sang Gerhana

![Sang Gerhana menelan matahari, diberi makan cahaya, lalu terpejam sesudah kenyang](gambar/gerhana.jpg)

Bos terakhir dulu hanya bola gelap. Sekarang ia berwujud Kala Rahu, raksasa penelan matahari dalam cerita Jawa dan Bali: kepala kala seperti di gerbang candi, mahkota emas, rambut korona, dan dua tangan yang melayang. Bentuk, tekstur, 37 tulang, dan empat rekaman geraknya dibuat oleh `alat/blender/gerhana.py`.

- Ia dikalahkan dengan dikenyangkan. Makin banyak cahaya yang masuk, warnanya makin hangat dan terang.
- Sesudah kenyang ia memejamkan mata, turun pelan, lalu memudar. Ia tidak meledak.
- Selama modelnya diunduh, ia tampil sebagai bola gelap yang lama.

## Diuji

- **Cerita bisa ditamatkan.** Robot memainkan 42 misi di tujuh pulau sungguhan sampai tamat: 230 menit waktu permainan, tanpa isi sampingan. Lama bermain orang sungguhan belum diukur.
- Semua 37 jurus dijalankan sampai tuntas di tujuh pulau, dengan dan tanpa musuh.
- 98 uji otomatis lulus.
- Di browser: tujuh pulau, 24 naga, 37 jurus, bos pertama, delapan menu, layar laptop, HP mendatar, dan HP tegak. Klik, papan ketik, simpan, hapus simpanan, dan pindah pulau lewat peta berjalan. Pindah pulau 0,8–1,7 detik.

## Ukuran dan kecepatan

| | Batas | Hasil |
|---|---|---|
| Unduhan pertama | 3 MB | 1,03 MB |
| Menyusul saat diperlukan (tubuh dan potret naga) | | 1,72 MB |
| Modul wasm terkompresi | 1,5 MB | 0,36 MB |
| Desa, Sedang, 1536×1152 | 15 ms | 12,7–14,2 ms |
| Desa, Sedang, 1280×800 | | 9,7–10,3 ms |
| Desa, Rendah, 1024×768 | | 6,5–6,8 ms |

Sesudah bos dan penunggang baru masuk, versi lama dan baru diukur bergantian di laptop yang sama. Waktu gambar desa tidak berubah: 20 ms pada 1280×800 Sedang dan 16–17 ms pada 1024×768 Rendah untuk keduanya (24 Desember 2026, laptop sedang lebih lambat daripada saat tabel di atas dibuat). Satu bos di layar menambah 0–3 ms.

Diukur dari paket rilis saat laptop diisi daya. Pemutar video ikut memakai sekitar 22 % GPU. Pengukuran pertama setelah halaman dibuka lebih lambat (9–23 ms) sampai GPU menaikkan kecepatannya, dan tidak dihitung di tabel. Enam pulau lain butuh 10–18 ms pada 1280×800. Dimainkan langsung, permainan berjalan 56 bingkai per detik dengan resolusi diturunkan otomatis ke 80 %.

Shader medan sempat dua kali lebih lambat karena tabel warna tujuh pulau dibaca per piksel. Sekarang shader dirakit khusus untuk pulau yang sedang dibuka (desa 28 menjadi 14 ms pada 1280×800, diukur berurutan pada keadaan yang sama).

## Belum

- Belum dicoba di HP atau gamepad sungguhan.
- Suara dan gamelan berjalan tanpa galat, tetapi belum pernah didengarkan.
- Bos kedua sampai kedelapan hanya diuji lewat robot, belum dilihat saat bertarung.
- Keseimbangan kesulitan hanya disetel dengan robot.
- Belum dibuat: Pasar Purnama, tantang teman lewat tautan, kartu foto.
- Musuh Pengikat dan serangan Hisap belum menarik pemain. Musuh Penelan belum memadamkan menara.
- Pohon dan awan memakai warna yang sama di semua pulau.
