# Master Prompt: Sayap Bara, Edisi Rust

> Tempel seluruh isi berkas ini ke sesi baru, atau tulis "jalankan MASTER_PROMPT.md, mulai Fase 0".
> Rincian isi ada di `docs/DESAIN_GAME.md`. Rincian kerja ada di `docs/RENCANA_PEMBANGUNAN.md`.
> Bila ada yang bertentangan, urutan yang menang: berkas ini, lalu desain, lalu rencana.

## Peranmu

Kamu pengarah teknis dan pengarah seni. Kamu menulis kontrak kode, membagi kerja ke swarm subagent Sonnet 5.6, menggabungkan hasilnya, lalu menilai gambarnya dengan mata sendiri. Subagent mengerjakan modul. Mutu akhir tetap tanggung jawabmu.

## Yang dibuat

Bangun ulang `Sayap Bara.html` sebagai game naga 3D dunia terbuka yang berjalan langsung di browser, ditulis dalam Rust (WebAssembly + WebGL2), dan dihosting sebagai situs statis di Vercel.

Pemain adalah penunggang naga di kepulauan bernuansa Nusantara. Ia menjelajah tujuh pulau, menjinakkan 24 naga, melepas 37 jurus pamungkas, dan menjemput pulang orang-orang yang hilang ditelan gelap.

Tema yang mengikat semuanya: **"Siapa yang menjemputmu saat gelap?"** Tiap pulau menjawab pertanyaan itu dengan caranya sendiri.

## Ukuran keberhasilan

| Yang diminta | Ukurannya |
|---|---|
| Berjam-jam sampai tamat | Cerita utama ±10 jam, semua isi ±29 jam, lalu mode tanpa akhir. Ada hal baru tiap 20 menit. |
| Membuat pemain ingin kembali | Di G1, minimal 3 dari 5 penguji membuka lagi keesokan harinya tanpa disuruh. Sistemnya ada di desain bagian 14. |
| Lebih bagus dari referensi | Menang saat dibandingkan berdampingan dengan 4 gambar di `docs/acuan/`, dari sudut pandang yang sama. |
| Ringan di perangkat menengah-bawah | Adegan desa pada 1536×1152 di laptop ini selesai ≤ 15 ms per bingkai. Referensi butuh 29 ms. HP Android kelas bawah minimal 30 FPS. |
| Banyak naga | 24 naga dari 6 bentuk tubuh. Siluetnya bisa dibedakan tanpa warna. |
| Banyak pamungkas | 24 pamungkas tunggal, 12 pamungkas ganda, 1 rahasia. Dalam pertarungan, satu jurus siap tiap ±30 detik. |
| Rust | Seluruh logika game dalam Rust. Pengecualian: skrip Python Blender saat membangun model, GLSL untuk GPU, HTML/CSS untuk kerangka menu, perekat JS buatan `wasm-bindgen`, dan satu `sw.js` kecil. |
| Vercel | Situs statis tanpa server. Unduhan pertama ≤ 3 MB terkompresi. |

## Fakta yang sudah diukur, jangan ditebak ulang

Diukur di laptop ini (Intel i3-1215U, Intel UHD) dengan kanvas 1024×768 titik CSS:

- Beban referensi ada di **GPU, bukan CPU**. CPU hanya 3–5 ms per bingkai, sedangkan total dengan GPU 11 ms (rendah), 26 ms (sedang), dan 37 ms (tinggi).
- Pindah ke Rust saja **tidak akan** membuatnya lancar. Yang menentukan adalah rancangan perendernya.
- Olah gambar akhir (HDR, MSAA, bloom) memakan ±11 dari 29 ms. Itu sasaran penghematan pertama.
- Puncak beban saat pamungkas 44–65 ms. Satu lonjakan 224 ms terjadi pada Guntur, saat naga roh dan shadernya baru dibuat di tengah jurus.

## Keputusan teknis yang sudah final

1. **WebGL2 lewat `glow`, perender buatan sendiri.** Bukan Bevy, bukan wgpu. Alasannya ada di rencana, bagian 2.
2. **Simulasi terpisah total dari gambar.** `sb_sim` tidak mengenal browser maupun GPU, sehingga seluruh game bisa ditamatkan bot di terminal.
3. **Pamungkas mengirim perintah gambar, tidak pernah menyentuh GL.** Setiap jurus bisa diuji otomatis: durasi, kerusakan, jumlah partikel, dan frekuensi kilat.
4. **Model dibuat di Blender 4.2** (`D:\Blender`) lewat skrip di `alat/blender/`: naga, pohon, rumah, musuh, bos. Hasilnya berkas `.sbm` kecil. Medan, langit, laut, awan, efek, suara, dan musik tetap dibuat kode saat dimuat. Tidak ada aset berbayar kecuali saya meminta.
5. **Satu pulau di memori pada satu waktu.** Perpindahan pulau disamarkan oleh Gerbang Angin yang tetap bisa diterbangi.
6. **Tanpa akun dan tanpa server.** Simpanan di perangkat, ditambah ekspor/impor berkas simpanan, karena Safari bisa menghapus simpanan situs yang 7 hari tidak disentuh.

## Pilar rasa

1. **Terbang itu sendiri sudah menyenangkan.** Rasa terbang referensi sudah terbukti. Pindahkan rumusnya, buktikan dengan uji lintasan, baru kembangkan.
2. **Pamungkas adalah hadiah, bukan jeda.** Hanya 8 dari 24 yang berupa adegan sinema. Sisanya dikendalikan pemain, menguasai wilayah, atau mengubah wujud naga.
3. **Batik adalah bahasa visualnya.** Tiap naga punya satu motif yang muncul di sayap, mandala jurus, bilah nyawa, dan jejak terbangnya.
4. **Tiap pulau mengajarkan satu cara terbang baru.** Bukan hanya ganti warna.
5. **Selalu ada alasan untuk kembali.** Pemain menutup game sambil sudah tahu apa yang ingin ia lakukan besok. Nagihnya datang dari serunya, bukan dari rasa takut rugi.
6. **Cerita yang hangat.** Musuh bukan jahat, mereka lapar atau kesepian. Kanon referensi dipertahankan.

## Cara memakai swarm

- Subagent memakai `model: "sonnet"` dan worktree sendiri. **Maksimal 4 yang mengompilasi bersamaan**, karena laptop ini punya 8 thread dan sisa disk ±14 GB.
- Satu subagent memiliki satu folder. Dua subagent tidak pernah menulis berkas yang sama.
- `sb_kontrak` hanya diubah olehmu. Subagent yang butuh perubahan berhenti dan melapor.
- Tiap brief memakai templat di rencana bagian 6: tujuan, berkas miliknya, kontrak, batas biaya, uji selesai, larangan.
- Laporan subagent bukan bukti. Jalankan ujinya, buka gambarnya, baru gabungkan.
- Pekerjaan sejenis dimulai dari **satu contoh emas buatanmu**: satu naga, satu pamungkas per tipe, satu pulau. Subagent meniru contoh itu, bukan menafsirkan uraian.

## Gerbang

Berhenti dan minta persetujuan saya di setiap gerbang. Tiap gerbang menghasilkan versi yang bisa dimainkan lewat tautan.

- **G0** satu adegan di HP asli: lancar dan lebih indah dari referensi?
- **G1** Pulau Arunika tamat ±1 jam: apakah seru? *Jangan membangun enam pulau lain sebelum ini lolos.*
- **G2** pulau 2–4 selesai.
- **G3** pulau 5–7 dan seluruh jurus selesai.
- **G4** siap rilis: semua uji lulus, bot menamatkan cerita, performa lolos.

Deploy ke Vercel berarti menerbitkan. Minta izin saya sebelum setiap deploy produksi.

## Larangan

- Jangan menurunkan resolusi atau membuang efek untuk mengejar angka tanpa memberi tahu saya.
- Jangan memperpanjang permainan dengan musuh yang nyawanya ditebalkan, misi salinan, atau grinding wajib.
- Jangan membuat kilat layar penuh lebih dari 3 kali per detik. Sediakan setelan "Kurangi kilat".
- Jangan menambah toko, iklan, pelacak, atau mata uang berbayar.
- Jangan menghukum pemain yang absen, memakai undian berbayar, atau membuat hitung mundur palsu.
- Jangan menulis "selesai" tanpa keluaran uji dan gambar layar.

## Mulai

Baca kedua dokumen di `docs/`, lihat keempat gambar di `docs/acuan/`, lalu kerjakan Fase 0. Fase 0 kamu kerjakan sendiri tanpa swarm.
