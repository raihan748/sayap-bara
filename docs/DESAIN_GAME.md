# Desain Game: Sayap Bara, Edisi Rust

Status: disetujui 23 Desember 2026. Tambahan pada hari yang sama: model dibuat di Blender (bagian 8) dan alasan untuk kembali (bagian 14).

## 1. Apa yang sudah dimiliki referensi

`Sayap Bara.html` (2.919 baris, Three.js r149) bukan purwarupa kasar. Isinya:

- 5 naga tunggangan, 5 pamungkas sinematik, 3 bos di Bagian 1, dan Bagian 2 berisi 5 bab.
- Satu peta 6 km dengan 5 wilayah, ditambah Arcapada. Ada siang-malam, cuaca, 5 balapan, 25 peti, dan 8 tugu.
- Rasa terbang yang matang: laju ditabung lewat tukikan, ada arus naik, bantuan menghindari tanah, dan meluncur rendah di atas air.

**Yang dipertahankan:** rumus terbang, kanon cerita, motif batik per naga, dan koreografi lima pamungkas lamanya.

**Yang menjadi alasan membangun ulang:**

| Kelemahan | Jawaban di edisi ini |
|---|---|
| Cerita dua bagian, perkiraan saya 1–2 jam (belum diukur) | 7 pulau, 42 misi utama, 21 kisah sampingan |
| Musuh kecil hanya satu bentuk (Bayang), dibedakan ukuran | 14 jenis musuh dengan perilaku berbeda |
| Semua pamungkas adalah adegan 5–8 detik tanpa kendali | 4 tipe pamungkas, 16 dari 24 tetap dimainkan pemain |
| Naga berbeda angka, tetapi tubuhnya satu bentuk | 6 bentuk tubuh |
| Peningkatan hanya 5 jalur × 5 tingkat | Level, ikatan, evolusi, pusaka, desa |
| Medan dekat tampak kabur, pohon bergumpal, rumah seragam | Bagian 8 |

## 2. Putaran bermain

- **30 detik:** terbang, bidik, sembur, hindari, ganti naga di udara, picu reaksi unsur.
- **5 menit:** satu kegiatan selesai (menara, balapan, teka-teki, penjinakan), hadiah langsung terpakai.
- **30 menit:** satu misi cerita, satu kemampuan atau naga baru, satu bagian desa pulih.
- **1,5 jam:** satu pulau tamat: bos, kristal, cerita bergerak, pulau berikutnya terbuka.

## 3. Naga

### 3.1 Formasi

Pemain membawa **3 naga** dan menggantinya di udara (tombol 1–3, atau usap potret di HP). Naga yang masuk langsung melakukan serangan masuk. Meter pamungkas penuh di angka 100. Naga aktif mengisi ±1,4 per detik tempur dan tiap naga cadangan 70% dari itu, sehingga satu jurus siap tiap ±30 detik.

Tiap naga punya semburan (tahan), satu keahlian (jeda 8–14 detik), satu sifat pasif, dan satu pamungkas.

### 3.2 Roda unsur

`Api → Es → Angin → Tanah → Petir → Air → Api`. Tanda panah berarti "kuat terhadap" (×1,5). Arah sebaliknya ×0,67. Cahaya dan Bayangan saling melukai ×1,5.

### 3.3 Reaksi unsur

Kenai musuh dengan dua unsur dalam 4 detik:

| Pasangan | Reaksi | Efek |
|---|---|---|
| Api + Es | Uap | Zirah musuh turun 25% selama 6 detik |
| Api + Angin | Kobaran | Api menjalar ke musuh sekitar |
| Petir + Air | Sengatan | Petir melompat ke 5 sasaran |
| Es + Air | Beku Total | Musuh kecil membeku 3 detik |
| Tanah + Air | Lumpur | Musuh melambat dan jatuh ke tanah |
| Petir + Angin | Badai | Sambaran susulan 4 kali |
| Tanah + Petir | Magnet | Musuh tersedot ke satu titik |
| Cahaya + Bayangan | Gerhana | Ledakan besar, mengisi 15% meter |

### 3.4 Enam bentuk tubuh

1. **Klasik**: empat kaki, dua sayap (bentuk referensi).
2. **Wyvern**: dua kaki, sayap besar, badan ramping.
3. **Naga ular**: panjang, bermahkota, tanpa sayap, berenang di udara. Mengambil bentuk naga pada seni Jawa dan Bali.
4. **Amfiter**: badan ular dengan sayap berbulu.
5. **Kolosal**: berat, berlapis, sayap pendek tebal.
6. **Pari**: badan menyatu dengan sayap, meluncur.

### 3.5 Daftar 24 naga dan pamungkasnya

Tipe: **S** sinema, **K** kendali (pemain mengemudikan jurusnya), **W** wilayah (medan tempur berubah dan menetap), **U** wujud (naga berubah 15 detik).

| # | Naga | Unsur, tubuh | Motif | Peran | Pamungkas | Tipe | Yang terjadi | Didapat |
|---|---|---|---|---|---|---|---|---|
| 1 | **Bara** | Api, klasik | parang | Seimbang | Surya Runtuh | S | Matahari kedua lahir di langit lalu jatuh | Awal |
| 2 | **Suluh** | Api, wyvern | lereng | Penyerang lincah | Seribu Kunang | K | Naga pecah jadi 1.000 kunang api, pemain mengemudikan kawanannya | P1 |
| 3 | **Lahar** | Api, kolosal | tumpal | Tahan pukul | Ibu Kawah | W | Gunung api kecil tumbuh dari tanah dan terus meletus | P5, cerita |
| 4 | **Beku** | Es, klasik | truntum | Tahan pukul | Hujan Tombak Es | S | Tombak raksasa turun lewat mandala, teratai es mekar lalu pecah | P4, cerita |
| 5 | **Embun** | Es, amfiter | sekar jagad | Penyembuh | Taman Musim Dingin | W | Taman bunga es: kawan sembuh, musuh membeku | P4 |
| 6 | **Gletser** | Es, kolosal | banji | Pengendali | Zaman Es | U | Menjadi raksasa gletser, tiap kepakan memicu longsor salju | P4 |
| 7 | **Guntur** | Petir, klasik | kilat | Penyerang berantai | Seribu Kilat | S | Naga petir raksasa menerkam dari mata badai | P6 |
| 8 | **Kilat** | Petir, wyvern | gringsing | Tercepat | Satu Kedip | K | Waktu melambat, pemain menandai sasaran, semuanya tertebas dalam satu garis | P3 |
| 9 | **Halilintar** | Petir, naga ular | udan liris | Penguasa area | Naga Langit | U | Tubuh jadi petir murni, jejak terbangnya terus menyambar | P6 |
| 10 | **Bayu** | Angin, klasik | mega mendung | Paling gesit | Mata Topan | S | Topan menelan musuh, seribu tebasan, langit terbuka | P6, cerita |
| 11 | **Layang** | Angin, amfiter | ceplok | Pengacau | Benang Gelasan | K | Seperti adu layangan: lilit musuh dengan benang cahaya, lalu tarik | P6 |
| 12 | **Puyuh** | Angin, pari | kapal kandas | Pengumpul | Empat Penjuru | W | Empat puting beliung menyeret semuanya ke tengah | P6 |
| 13 | **Fajar** | Cahaya, klasik | kawung | Serba kuat | Fajar Pertama | S | Matahari kecil terbit dari mandala, sinarnya membuka seperti bunga | P7, cerita |
| 14 | **Senja** | Cahaya, amfiter | kawung muda | Pelindung | Lentera Pulang | W | Ratusan lentera naik, masing-masing jadi perisai dan peluru pencari | P7, cerita |
| 15 | **Kencana** | Cahaya, naga ular | sidomukti | Penguat | Gamelan Semesta | K | Lingkaran gong raksasa, ketukan tepat pemain jadi gelombang kejut | P2 |
| 16 | **Arang** | Bayangan, klasik | retak | Pembunuh senyap | Topeng Seribu Wajah | U | Empat bayangan menirukan semua gerak pemain | P7, cerita |
| 17 | **Wengi** | Bayangan, wyvern | tambal | Pelemah | Lakon Bayangan | S | Layar jadi kelir wayang kulit, musuh kalah sebagai siluet | P5 |
| 18 | **Kala** | Bayangan, kolosal | retak emas | Raksasa | Gerhana Total | S | Menelan matahari, lalu memuntahkannya kembali | Rahasia |
| 19 | **Watu** | Tanah, kolosal | tambal batu | Zirah | Candi Bangkit | W | Candi muncul dari tanah, stupanya menghantam dan jadi pelindung | P2, cerita |
| 20 | **Rimba** | Tanah, klasik | pucuk rebung | Penjerat | Hutan Menelan | W | Hutan tumbuh seketika, akar mengikat musuh dan menyembuhkan | P1, cerita |
| 21 | **Gading** | Tanah, wyvern | kawung tulang | Pemecah zirah | Tulang Purba | U | Rangka naga purba bangkit dan menjadi zirah raksasa | P2 |
| 22 | **Segara** | Air, pari | semen laut | Pendorong | Ombak Penjuru | K | Pemain menunggangi dan membelokkan tsunami | P3, cerita |
| 23 | **Karang** | Air, kolosal | terumbu | Pembalik serangan | Istana Karang | U | Zirah karang memantulkan semua peluru | P3 |
| 24 | **Palung** | Air, naga ular | riak | Pemburu | Dasar Samudra | S | Langit jadi permukaan laut, bayangan raksasa menelan arena | P5 |

Sebaran tipe: 8 sinema, 5 kendali, 6 wilayah, 5 wujud.

Wengi dan Lakon Bayangan sengaja dibuat datar seperti wayang kulit. Ini jurus yang paling murah untuk GPU dan paling tidak mirip game lain.

### 3.6 Dua belas pamungkas ganda

Syarat: dua naga di formasi, meter keduanya penuh, dan ikatan masing-masing minimal 5. Tahan tombol pamungkas satu detik.

| Unsur | Nama | Unsur | Nama |
|---|---|---|---|
| Api + Angin | Naga Pusaran Api | Petir + Angin | Induk Badai |
| Api + Es | Napas Dua Musim | Angin + Cahaya | Aurora Nusantara |
| Api + Bayangan | Bara Hitam | Cahaya + Bayangan | Mentari Terbelah |
| Es + Petir | Kaca Guntur | Tanah + Api | Cincin Gunung |
| Es + Air | Kutub Runtuh | Tanah + Air | Pulau Lahir |
| Petir + Air | Laut Menyala | Tanah + Cahaya | Candi Matahari |

**Rahasia (ke-37): Nagaraja.** Terbuka saat memiliki naga dewasa dari kedelapan unsur. Semua naga yang dimiliki pemain datang bersama.

### 3.7 Aturan pamungkas

- Tiap jurus punya 3 tingkat kebangkitan (ikatan 1, 5, 10). Tingkat menambah babak pertunjukan, bukan hanya angka.
- Jurus sinema tampil penuh pertama kali, selanjutnya versi 2,5–3,5 detik. Selalu bisa dilewati, kerusakannya tetap masuk.
- Jurus sinema memberi satu momen tekan-tepat: berhasil berarti kerusakan +20%, gagal tidak dihukum.
- Kalau tidak ada musuh di sekitar, tombol memutar "pamer" pendek tanpa menghabiskan meter.

## 4. Pertumbuhan

| Sistem | Isi |
|---|---|
| **Level naga** 1–40 | XP penuh untuk 3 naga formasi, 60% untuk naga di kandang. Naga baru datang mendekati level pulaunya, jadi tidak perlu melatih dari nol. |
| **Ikatan** 1–10 | Naik karena terbang bersama, memberi makan, dan kisah pribadi naga. Membuka keahlian dan tingkat pamungkas. |
| **Evolusi** | Muda → Dewasa (level 15) → Purba (level 30). Bentuk tubuh berubah nyata: tanduk, bentang sayap, dan motif menyala. |
| **Pusaka** | 3 slot per naga. Berisi pengubah perilaku, contoh: "sembur saat menukik membekukan". Bukan sekadar +5%. |
| **Penunggang** | 3 cabang keahlian: Angin (terbang), Bara (tempur), Lentera (jelajah). |
| **Desa Arunika** | 8 bangunan × 3 tingkat: kandang, pandai pusaka, dapur, menara angin, balai gamelan, kebun, perpustakaan lontar, altar. Warga yang dijemput pulang benar-benar tinggal di sini. |

Mata uangnya satu, **Sisik**. Pemasukan seluruh isi ±30.000. Pengeluaran: peningkatan ±14.000, desa ±9.000, evolusi ±7.000.

Bahan evolusi (**Inti Unsur**) dijamin dari bos dan teka-teki, tidak pernah dari undian.

### Kurva level

Pemain yang hanya mengejar cerita dan mengambil sepertiga isi sampingan harus selalu cukup kuat. Level musuh disamakan dengan level pemain jalur cerita saat baru masuk pulau. Hasil hitungan skrip:

| Pulau | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|
| Level pemain jalur cerita, saat pulau tamat | 7 | 12 | 16 | 20 | 24 | 28 | 32 |
| Level pemain yang mengambil semua, saat pulau tamat | 9 | 14 | 20 | 25 | 30 | 34 | 39 |
| **Level musuh** | 1–3 | 7 | 12 | 16 | 20 | 24 | 28 |

## 5. Tujuh pulau

Setiap peta 4×4 km dengan sel 4 m, lebih rapat daripada sel 6 m milik referensi. Dengan laju jelajah, peta terlintasi dalam ±110 detik, dan jauh lebih cepat dengan menukik.

| # | Pulau | Rupa | Cara terbang baru | Bos utama |
|---|---|---|---|---|
| 1 | **Arunika** | Sawah berundak, sungai, desa | Kepak, tukik, meluncur | **Akar Murka**, pohon beringin yang digerakkan gelap |
| 2 | **Gurun Kencana** | Ngarai, candi terkubur, badai pasir | Arus naik panas dan celah sempit | **Watu Murka** (dikembangkan dari referensi) |
| 3 | **Laut Segara** | Karst, terumbu, kapal karam, badai | Menyelam, stamina menjadi napas | **Penelan Kapal**, gurita sebesar pulau |
| 4 | **Himawan** | Tebing es, danau beku, aurora | Gaung: raungan membuka jalan dan memicu longsor | **Kidung Beku**, makhluk es yang bernyanyi, serangannya mengikuti irama |
| 5 | **Kawah Geni** | Gugusan gunung api, hujan abu | Letusan berjadwal sebagai pelontar | **Geni Ulo** (dikembangkan) |
| 6 | **Langit Mega** | Pulau melayang, awan badai | Arus jet, rel angin berkecepatan tinggi | **Kala Gelap** (dikembangkan) |
| 7 | **Arcapada** | Pulau pecah yang dirantai, malam abadi | Cahaya jadi bekal, terbang tanpa lentera melemahkan | **Raka** (2 duel), **Sang Gerhana** |

Isi tiap pulau: 6 misi utama, 8 menara, 4 balapan, 15 peti, 5 teka-teki, 3 kisah sampingan, 2 bos kecil, dan 3–5 naga.

Musuh tiap pulau punya kelemahan yang bisa dijawab dari naga yang sudah tersedia. Contoh: musuh Laut Segara berunsur Air, dan Kilat (Petir) didapat di pulau itu.

### Jenis tujuan misi

Kejar, kawal, pertahankan, serbu menara, balapan bercerita, terjun bebas, selamatkan warga, menyusup dalam gelap, teka-teki gaung, menyelam, pertempuran armada, bos. Dalam satu pulau, jenis yang sama tidak dipakai dua kali berturut-turut.

## 6. Cerita

Kanon referensi dipertahankan: Kala Gelap dulu bernama Kala Fajar, naga milik Nenek Wulan. Ia bukan pencuri, ia penjaga yang kehabisan cahaya. Raka adalah anak yang menyalakan lentera setiap malam dan tidak pernah dijemput.

Referensi menumpuk pengungkapan itu di Bagian 2. Di sini benih ceritanya disebar sejak awal:

| Babak | Garis cerita | Orang yang menunggu dijemput |
|---|---|---|
| 1 Arunika | Langit gelap, kristal pertama dirampas. Bara memilih penunggangnya. | Nelayan tua yang menunggu di dermaga kosong |
| 2 Gurun Kencana | Penunggang Topeng muncul sebagai pesaing yang selalu selangkah di depan. | Penjaga candi yang lupa siapa yang ia jaga |
| 3 Laut Segara | Telur hangat ditemukan di kapal karam. Ada lentera tua di sampingnya. | Awak kapal yang masih mengirim isyarat lampu |
| 4 Himawan | Telur menetas: **Senja**. Kala Gelap datang, tetapi tidak menyerang Senja. | Pendaki yang nyanyiannya masih bergema |
| 5 Kawah Geni | Penunggang Topeng menolong pemain, lalu mengambil kristal. Kita melihat bekas luka Kala. | Pandai besi yang menyalakan tungku agar anaknya melihat jalan |
| 6 Langit Mega | Kala Gelap dikalahkan. Matahari padam. Kita baru saja mengalahkan penjaganya. | Nenek Wulan sendiri |
| 7 Arcapada | Topeng dibuka: Raka. Senja diculik, Raka dikhianati, Sang Gerhana diberi makan cahaya sampai kenyang. | Raka, dan semua yang hilang |

Akhir cerita: Sang Gerhana tidak dibunuh, ia dikenyangkan. Sesudah tamat, kisah rahasia "Lentera Terakhir" mengembalikan Kala Fajar sebagai naga ke-24.

Naskah dalam bahasa Indonesia sehari-hari, kalimat pendek. Teks dipisah dari kode supaya bahasa lain bisa ditambahkan kelak.

## 7. Berapa lama tamatnya

| Isi | Hitungan | Jam |
|---|---|---|
| 42 misi utama | × 9,5 menit | 6,7 |
| Menjelajah di sela misi | 7 pulau × 20 menit | 2,3 |
| 10 naga dalam cerita | × 8 menit | 1,3 |
| **Cerita utama** | | **±10** |
| Menara 56, balapan 28, peti 105, teka-teki 35 | | 8,3 |
| 21 kisah sampingan | × 10 menit | 3,5 |
| 14 naga pilihan | × 8 menit | 1,9 |
| Evolusi, pusaka, desa, menara akhir | | 5,0 |
| **Semua isi** | | **±29** |

Ini target rancangan, belum terbukti. Bot di Fase 5 mengukur waktu minimum tiap misi, lalu Anda memainkan pulau pertama di G1 untuk mengoreksi perkiraan menitnya.

### Sesudah tamat

- **Menara Seribu Sayap**: lantai acak, pilih satu berkah tiap 3 lantai, bos tiap 10 lantai.
- **Gerhana 1–5**: ulang cerita dengan musuh yang punya pola baru dan pusaka lebih langka.
- **Tantangan Harian** versi sulit. Versi dasarnya sudah ada sejak pulau pertama, lihat bagian 14.
- **Rangkaian bos** dan **adu waktu melawan bayangan rekor sendiri**.

## 8. Arah visual: "Batik Cahaya"

Dunia bergaya lukisan hangat dengan bayangan panjang. Tenaga naga digambar sebagai batik yang menyala. Bukan realistis, bukan kartun polos.

| Bagian | Referensi (lihat `docs/acuan/`) | Edisi ini | Biaya GPU |
|---|---|---|---|
| Bayangan medan | Peta bayangan radius 105 m | **Peta cakrawala** dipanggang saat dimuat: seluruh gunung punya bayangan panjang yang bergerak sepanjang hari | 1 bacaan tekstur |
| Permukaan tanah | Satu tekstur warna buram | 8 bahan (rumput, sawah, tanah, batu, pasir, salju, abu, lahar) berbaur menurut tinggi | 2–3 bacaan |
| Pohon | Gumpalan polos | Model Blender: daun berlapis dengan cahaya tembus, 3 tingkat rincian, lalu gambar tiruan untuk yang jauh | Lebih murah |
| Rumah | Satu bentuk diulang berbaris | Model Blender dari rangkaian modul: joglo, gadang, honai, tongkonan, rumah apung. Jendela menyala saat malam | Sama |
| Laut | Baik | Ditambah kedalaman, buih mengikuti pantai, dan jejak saat naga meluncur rendah | Sama |
| Naga | Sudah bagus | Model Blender dengan relief sisik dan bayangan celah yang dilukis skrip, sayap tembus cahaya, sisik berkilau, motif batik berdenyut mengikuti meter, 6 bentuk tubuh | Sedikit naik |
| Awan | Papan bertumpuk | Papan dengan pencahayaan 6 arah, digambar setengah resolusi | Lebih murah |
| Cahaya meluber | HDR 5 tingkat | Topeng cahaya di kanal alfa, 3–4 tingkat mulai dari seperempat resolusi | Jauh lebih murah |
| Antarmuka | Rapi, umum | Bingkai motif sesuai naga aktif, ikon digambar sendiri, dua huruf referensi dihosting sendiri | Tidak ada |

### Kesan pertama: "Seribu Pelita di Fajar"

Permintaan Anda: detik pertama harus terasa **indah dan magis**. Pembukanya memakai motif inti cerita, yaitu lentera yang dinyalakan supaya seseorang dijemput pulang.

| Detik | Yang dilihat pemain | Yang membuatnya magis |
|---|---|---|
| Memuat | Langit malam berangsur fajar. Huruf "Sayap Bara" terbakar terisi dari kiri ke kanan | Menunggu pun menjadi tontonan, tanpa bilah muat biasa |
| 0–2 | Siluet gunung di atas lautan kabut, bintang terakhir masih menyala | Dari layar muat langsung menyatu, tidak ada kedipan |
| 2–6 | Ratusan pelita naik dari laut. Bara muncul di antaranya, batik sayapnya menyala | Pita cahaya bermotif parang mengikuti ujung sayap |
| Selama judul | Matahari benar-benar terbit di samping gunung | Tidak ada dua detik yang sama |
| Tekan Terbang | Kamera mengayun ke belakang Bara, kendali berpindah di tempat yang sama. Bila ditekan sebelum Bara muncul, adegan dipercepat sampai ia tampil (paling lama 3 detik) | Tidak ada potongan antara film dan permainan |

- Satu pelita berwarna biru naik sendirian, agak jauh dari yang lain. Itu milik Raka. Tidak dijelaskan sampai babak 7.
- Fajar dan senja berjalan lebih lambat daripada jam lain, supaya cahaya terindah tidak lewat begitu saja.
- Pelita, kunang-kunang, dan pita sayap tetap ada saat bermain, bukan hanya di layar judul.
- Layar judul hanya berisi judul dan tombol. Daftar kendali pindah ke tombol "Kendali" dan layar jeda, karena petunjuk terbang sudah mengajarkannya sambil bermain.
- Batas biaya: tambahan ≤ 1,5 ms pada desa 1536×1152 di laptop ini, dan ≤ 5 panggilan gambar.
- Bunyi pembuka (gong, angin, gamelan pelog) menyusul bersama `sb_suara` di Fase 1. Browser baru mengizinkan suara sesudah pemain menekan tombol.

### Model dari Blender

Naga, pohon, rumah, musuh, bos, dan penunggang dibuat di Blender 4.2. Medan, langit, laut, awan, dan cahaya jurus tetap dibuat kode, karena lebih ringan dan bisa berubah sepanjang hari.

- Tiap model lahir dari skrip Python di `alat/blender/`, lalu disimpan juga sebagai berkas `.blend`. Anda bisa membukanya di Blender, dan suntingan tangan tidak akan tertimpa. Mengekspor suntingan tangan ke dalam game menyusul di Fase 1.
- Skrip membangun bentuk ringan, melukis sisik, lempeng perut, dan motif batik di atasnya, lalu menghitung bayangan celah dengan tembakan sinar.
- Enam bentuk tubuh naga masing-masing satu model dasar. Tanduk, ekor, motif, warna, dan tahap evolusi dipasang di atasnya, sehingga 24 naga tidak berarti 24 unduhan.

**Aturan komposisi:** dari titik mana pun di udara harus terlihat minimal satu penanda besar yang mengundang (gunung, candi, pulau melayang, badai).

## 9. Musuh

14 jenis kecil, masing-masing mengajarkan satu hal:

Bayang (pengejar), Bayang Kembar (harus jatuh bersamaan), Pelontar (menembak dari darat), Perisai Batu (hanya terbuka dari belakang), Penyelam (menukik dari matahari), Kawanan Abu (satu tubuh dari ratusan), Pengikat (rantai yang menarik turun), Penyanyi (menguatkan kawannya), Cermin (memantulkan peluru), Penelan Cahaya (mematikan menara), Ranjau Es, Ubur Petir, Pasukan Topeng (menirukan naga pemain), Pari Induk (melahirkan Bayang).

Bos utama punya 3 babak dan durasi target 4–6 menit. Tiap babak mengubah medan, bukan hanya mempercepat serangan. Serangan mematikan selalu didahului tanda bentuk dan suara minimal 0,8 detik.

## 10. Suara

Semua disintesis dari kode Rust saat dimuat, lalu diputar lewat WebAudio.

- Musik disusun dari potongan nada pendek (saron, bonang, gong, suling, kendang, dawai) oleh pengurut nada. Lapisan bertambah saat tempur, bos, dan pamungkas.
- Tiap pulau punya laras dan tema sendiri. Tiap naga punya motif 4 nada yang muncul di pamungkasnya.

## 11. Kendali dan aksesibilitas

- HP: tongkat kiri, tombol kanan yang bisa dipindah dan diperbesar, bantuan bidik kuat. Laptop: papan ketik dan mouse. Gamepad didukung.
- Setelan: ukuran teks, kurangi kilat, kurangi guncangan, pola selain warna untuk unsur, takarir semua dialog, tahan/ketuk, tingkat kesulitan yang bisa diubah kapan saja.
- Main satu sesi pendek tetap berarti: simpan otomatis tiap 15 detik dan setiap kejadian penting.

## 12. Bukan tujuan

Multipemain, akun, papan peringkat daring, toko, iklan, suara pengisi, dan dukungan browser tanpa WebGL2.

## 13. Keputusan saya yang bisa Anda ubah

1. Judul tetap **Sayap Bara**, dan ini versi penuh dari cerita yang sama, bukan sekuel.
2. Model dibuat di Blender atas permintaan Anda. Medan, langit, laut, awan, efek, suara, dan musik tetap dibuat kode. Meshy dan ElevenLabs tersambung di akun Anda, tetapi memakan kredit, jadi tidak dipakai.
3. Bahasa pertama hanya Indonesia.
4. Nama naga ular memakai bentuk umum seni Nusantara. Nama tokoh suci sengaja dihindari.

## 14. Alasan untuk kembali

Sasarannya: pemain menutup game sambil sudah tahu apa yang ingin ia lakukan besok. Semua sistem ini berjalan tanpa server dan tanpa akun.

### Di dalam satu sesi

| Jarak waktu | Yang membuat pemain berkata "sekali lagi" |
|---|---|
| Tiap 30 detik | Terbang rendah, tepat menghindar, dan reaksi unsur memberi percikan, bunyi, dan angka beruntun |
| Tiap 3–5 menit | Satu hadiah yang langsung terlihat: pusaka, Sisik, warga pulang, atau rekor pecah |
| Tiap 20 menit | Hal yang benar-benar baru: naga, jurus, cara terbang, atau tempat |
| Gagal | Ulang balapan atau menara dalam waktu kurang dari 1 detik, bayangan rekor langsung ikut terbang |
| Akan berhenti | Api unggun: naga tidur, layar menampilkan tiga hal yang hampir tercapai, misalnya "2 km lagi telur ini menetas" |

### Dari hari ke hari

| Sistem | Cara kerja | Mengapa pemain kembali |
|---|---|---|
| **Naga yang menunggu** | Naga menyambut dengan gerak khas saat pemain datang lagi. Ikatan tinggi membuka sapaan baru. | Ada yang menyambut, sejalan dengan tema "siapa yang menjemputmu" |
| **Penjelajahan kandang** | Kirim sampai 3 naga cadangan menjelajah 2–12 jam. Mereka pulang membawa bahan dan satu kartu cerita bergambar. | Selalu ada yang dibuka saat kembali |
| **Telur** | Menetas setelah menempuh jarak terbang, bukan setelah menunggu. Isinya diketahui unsurnya, coraknya kejutan. | Terbang tanpa tujuan pun berguna |
| **Tantangan Harian** | 3 tugas kecil ±10 menit, sama untuk semua pemain dari benih tanggal | Alasan singkat untuk membuka game |
| **Pohon Lentera** | Tiap hari bermain menyalakan satu lentera di desa. Tiap 7 lentera membuka hiasan. Hari yang terlewat **tidak memadamkan** apa pun. | Kemajuan yang terlihat tanpa rasa dihukum |
| **Pasar Purnama** | Mengikuti fase bulan sungguhan: tiga hari di sekitar purnama ada balapan malam dan corak khusus. Yang terlewat selalu kembali bulan berikutnya. | Peristiwa yang ditunggu |

### Dari minggu ke minggu

- **Album Lontar**: 24 naga × 4 corak batik, 14 musuh, 105 peti, 37 jurus. Halaman kosong menampilkan siluet dan petunjuk.
- **Penguasaan**: tiap balapan dan jurus punya medali perunggu sampai emas, dan rapor terbang pribadi.
- **Tantang teman**: rekor balapan dikemas ke dalam tautan. Teman yang membukanya balapan melawan bayangan Anda, tanpa akun.
- **Kartu foto**: mode foto membuat gambar naga siap dibagikan.
- **Pasang ke layar utama**, supaya membukanya semudah membuka aplikasi.

### Batas yang saya pasang

Game ini kemungkinan besar dimainkan anak dan remaja. Nagihnya harus datang dari serunya, bukan dari rasa takut rugi:

- Tidak ada undian berbayar, hitung mundur palsu, atau hadiah yang hangus karena absen.
- Tidak ada energi yang memaksa menunggu. Pemain boleh bermain sepuasnya.
- Setelah 90 menit, naga mengajak beristirahat satu kali. Bisa dimatikan di setelan.

### Cara membuktikannya

Daya tarik tidak bisa dijamin dari rancangan, jadi diukur di G1 dengan 5 orang penguji: minimal 3 orang membuka lagi keesokan harinya **tanpa disuruh**, dan minimal 3 orang bermain lebih lama dari yang mereka rencanakan. Kalau tidak tercapai, inti permainannya yang diperbaiki, bukan ditambah hadiah.
