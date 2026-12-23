# Aturan swarm Sayap Bara (baca sekali, lalu kerja)

Game terbang naga di browser. Rust ke WebAssembly, WebGL2 lewat `glow`, tanpa mesin jadi. Kode, komentar, dan teks pemain berbahasa Indonesia.

**Mulai:** di worktree Anda jalankan `git merge --ff-only fase-0`. Commit terakhir harus "Kontrak swarm". Lalu baca hanya: berkas ini, berkas kontrak yang disebut di tugas (`crates/sb_kontrak/src/`), dan berkas milik Anda. Jangan membaca seluruh repo atau dokumen lain.

**Hemat kuota, ini penting:**
- Tulis berkas lengkap sekaligus, bukan sedikit demi sedikit. Gabungkan beberapa perintah dalam satu panggilan. Sasaran: selesai dalam ±25 panggilan alat.
- Saring keluaran: `cargo test ... 2>&1 | grep -E "^error|test result|panicked" -A6 | head -40`.
- Jangan membuat subagent, jangan membuka browser, jangan menulis dokumen tambahan.

**Batas:**
- Hanya ubah berkas di MILIKMU. Tanda tangan fungsi publik yang sudah ada tidak boleh berubah, karena pengarah sudah memanggilnya. Boleh menambah fungsi dan berkas baru di folder milik Anda.
- `sb_kontrak` hanya dibaca. Kalau kurang, akali di dalam milik Anda dan sebutkan di laporan.
- Tidak ada pustaka baru. Tidak ada `unwrap`, `expect`, `panic`, atau indeks mentah yang bisa keluar batas di luar uji.
- Rust edisi 2024, glam 0.34, gaya padat seperti kode yang ada, komentar hanya untuk alasan yang tidak terlihat. Tanpa peringatan kompilator.
- Data di crate lain (`sb_isi`) sekarang hanya contoh satu butir; rekan lain sedang mengisinya. Uji Anda harus lolos dengan data contoh maupun data penuh.

**Merakit:** `export CARGO_BUILD_JOBS=2`, selalu `--profile cepat`, selalu `-p crate_milikmu`. Untuk crate yang menyentuh browser: `cargo check --profile cepat --target wasm32-unknown-unknown -p crate`.

**Sumbu:** x timur, y atas, z selatan, meter, detik. Naga ±12 m panjang, bentang sayap ±23 m, laju jelajah 36 m/detik, menukik sampai 118. Peta 4×4 km, laut di y = 0.

**Rasa:** "Batik Cahaya": malam indigo, emas, bara, motif batik yang menyala. Indah dan magis, bukan gelap dan kasar. Kilat layar paling banyak 3 per detik.

**Selesai:** uji crate Anda lolos, lalu commit di cabang worktree Anda dengan pesan berakhiran `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`. Jangan push, jangan merge ke `fase-0`. Kalau kerja panjang, commit di tengah jalan.

**Laporan akhir ≤ 120 kata:** nama cabang, hasil uji apa adanya, yang belum selesai, hal yang harus diketahui pengarah saat menyambung.
