# Hasil Fase 0: pembuktian

23 Desember 2026, cabang `fase-0`. Diukur di laptop i3-1215U, Intel UHD, dari paket rilis.

![Desa dari game baru](gambar/desa.jpg)

Pembanding dari game asli: [03-desa.jpg](../acuan/03-desa.jpg).

## Syarat G0

| Syarat | Batas | Hasil |
|---|---|---|
| Desa 1536×1152, tingkat Sedang, laptop diisi daya | ≤ 15 ms | **12,4 ms** (terlama 16,4) |
| Segitiga dan panggilan gambar, tingkat Sedang | ≤ 300 ribu dan ≤ 150 | 176 ribu dan 36 |
| Unduhan pertama | ≤ 3 MB | 0,62 MB |
| Modul wasm terkompresi | ≤ 1,5 MB | 0,15 MB |
| Siap main (server lokal, jadi tanpa waktu unduh internet) | ≤ 4 detik | 2,2 detik |
| Lebih indah dari `03-desa.jpg` | dinilai Anda | menunggu |
| Terbuka dan lancar di HP Anda | dinilai Anda | menunggu pratinjau Vercel |

Waktu bingkai lain saat diisi daya: Rendah 1024×768 5,9 ms, Tinggi 1536×1152 13,5 ms, puncak gunung 9,5 ms.

**Dengan baterai laptop ini jauh lebih lambat.** Adegan desa yang sama butuh sekitar 45 ms, sedangkan game asli 75–80 ms bila diukur bergantian. Penyesuai resolusi menurunkan ketajaman lalu tingkat gambar bila bingkai tersendat. Kerjanya baru diuji lewat simulasi beban, belum dilihat pada layar sungguhan.

Angka desa dan siap main di atas diukur **sebelum** pembukaan "Seribu Pelita" ditambahkan. Saat pembukaan selesai, laptop sedang memakai baterai dan game lain terbuka, jadi angka mutlaknya belum diulang. Yang sudah diukur adalah tambahan bebannya, dengan dan tanpa cahaya baru secara bergantian pada keadaan itu:

| Tempat, tingkat Sedang | Tambahan |
|---|---|
| Desa siang 1536×1152 | 0,1 ms |
| Desa malam 1536×1152 | 1,5 ms (tepat di batas) |
| Layar judul 1697×1060 | 0,75 ms, dari total 9,8 ms |

## Kesan pertama: "Seribu Pelita di Fajar"

![Layar judul](gambar/pembuka.jpg)

- Layar muat adalah fajar yang menyingsing. Huruf judul terbakar terisi dari kiri ke kanan sebagai tanda kemajuan.
- Bentuk gunungnya sama dengan adegan pertama, jadi keduanya larut tanpa kedipan.
- Ratusan pelita, kabut pagi, dan pita bara dari ujung sayap. Satu pelita biru adalah milik Raka.
- Menekan Terbang kapan pun membawa pemain ke kendali dalam 3 detik atau kurang (diuji otomatis pada enam saat berbeda), di tempat yang sama, tanpa potongan.
- Malam hari di desa kini juga dipenuhi pelita. Fajar dan senja berjalan lebih lambat, sehingga satu hari sekitar setengah jam.
- Di tingkat Rendah pelitanya separuh, tetapi nyalanya ditambah karena pendar layar mati di sana.

| Memuat | Awal terbang | HP tegak |
|---|---|---|
| ![](gambar/muat.jpg) | ![](gambar/awal-terbang.jpg) | ![](gambar/hp-judul.jpg) |

## Yang sudah jadi

- Pulau Arunika: medan, sawah berundak, sungai, laut, langit siang dan malam, awan.
- Model dari Blender: Bara dan penunggangnya (63 tulang), pohon, rumah.
- Kendali papan ketik, mouse, sentuh, dan gamepad. Mendarat, berjalan, lepas landas, jeda.
- Layar muat, petunjuk terbang pertama, papan laju dan tinggi.
- Rasa terbang dicocokkan otomatis dengan rekaman fisika game asli.
- 43 uji lolos.

| Malam | Dekat | HP mendatar |
|---|---|---|
| ![](gambar/malam.jpg) | ![](gambar/bara.jpg) | ![](gambar/hp.jpg) |

## Yang belum

- Tidak ada suara, musuh, jurus, misi, atau simpanan. Itu mulai Fase 1.
- Gamepad hanya lolos uji unit, belum dicoba dengan perangkat asli.
- Gerak larut dari layar muat ke adegan dan ayunan kamera baru diperiksa lewat gambar berurutan, belum ditonton langsung dengan mata pada layar sungguhan.
- FPS nyata belum terukur, karena panel browser membatasi laju saat tersembunyi. Angka di atas adalah waktu kerja per bingkai.
- Pergantian rincian pohon masih terlihat berbintik. Bayangan naga sedikit lepas dari kakinya saat berdiri.
- Tipe data musuh, misi, dan simpanan belum ada di `sb_kontrak`. Ini harus selesai sebelum swarm mulai.
- Mengekspor `.blend` yang disunting tangan belum bisa. Suntingannya sudah terlindung dari penimpaan.

## Mencoba sendiri

`node alat/sajikan.mjs`, lalu buka http://localhost:8124. Tambahkan `?mutu=1` sampai `?mutu=3` untuk memaksa tingkat gambar, `?jam=0.93` untuk malam.
