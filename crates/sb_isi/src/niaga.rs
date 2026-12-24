//! Pusaka, bangunan desa, dan kartu cerita penjelajahan kandang.
use sb_kontrak::isi::EfekPusaka::*;
use sb_kontrak::isi::*;

const fn p(nama: &'static str, efek: EfekPusaka, harga: u32, kalimat: &'static str) -> DataPusaka {
    DataPusaka { nama, kalimat, efek, harga }
}

pub static PUSAKA: &[DataPusaka] = &[
    p("Sisik Embun", TukikMembekukan, 200, "Menukik membekukan musuh di dekatmu."),
    p("Bulu Bara", KepakMembakar, 250, "Terbang melesat di dekat musuh membakarnya."),
    p("Selendang Asap", HindarMeledak, 300, "Menghindar meninggalkan letupan."),
    p("Taring Cabang", SemburBercabang, 380, "Semburanmu pecah menjadi tiga."),
    p("Gelang Lincah", MeterDariHindar, 420, "Menghindar tepat waktu mengisi meter pamungkas."),
    p("Kendi Wulan", PulihDariReaksi, 480, "Setiap reaksi unsur memulihkan sedikit nyawa."),
    p("Caping Penjaga", PerisaiSaatGenting, 550, "Saat nyawa menipis, perisai muncul sendiri."),
    p("Mata Lentera", PeluruPencari, 620, "Pelurumu membelok mencari musuh."),
    p("Lonceng Angin", LajuTempur, 680, "Semburanmu lebih panas saat kamu melaju kencang."),
    p("Kantong Jamu", TenagaSaatMenang, 740, "Tiap musuh tumbang memulihkan sedikit nyawa dan meter pamungkas."),
    p("Cermin Sawah", ReaksiLebar, 820, "Reaksi unsur menjalar lebih jauh."),
    p("Keris Pelangi", GantiMenyambar, 900, "Berganti naga memicu sambaran."),
];

const fn b(nama: &'static str, manfaat: [&'static str; 3]) -> DataBangunan {
    DataBangunan { nama, manfaat, harga: [150, 350, 650] }
}

/// Kandang, pandai pusaka, dapur, menara angin, balai gamelan, kebun, perpustakaan lontar, altar.
pub static BANGUNAN: &[DataBangunan] = &[
    b("Kandang", ["1 naga bisa menjelajah", "2 naga bisa menjelajah", "3 naga bisa menjelajah"]),
    b("Pandai Pusaka", ["Harga pusaka turun 10%", "Harga pusaka turun 20%", "Harga pusaka turun 30%"]),
    b("Dapur", ["Suapan menambah lebih banyak ikatan", "Bekal menambah nyawa naga", "Masakan menambah XP"]),
    b("Menara Angin", ["Stamina terbang bertambah seperempat", "Kepakan mengangkat lebih kuat", "Naga terbang lebih kencang"]),
    b("Balai Gamelan", ["Meter pamungkas terisi lebih cepat", "Jurus pamungkas lebih kuat", "Meter terisi sepertiga saat tempur dimulai"]),
    b("Kebun", ["Hadiah harian dan bekal jelajah bertambah", "Hadiah harian dan bekal jelajah bertambah lagi", "Tiap hari satu hadiah harian berisi Inti"]),
    b("Perpustakaan Lontar", ["Kelemahan semua musuh terbuka di Album", "Letak peti terlihat dari jauh", "Letak sarang naga terlihat dari jauh"]),
    b("Altar", ["Evolusi lebih murah, nyawa naga naik", "Evolusi makin murah, nyawa naga naik lagi", "Naga di kandang belajar lebih cepat"]),
];

/// Judul dan isi singkat.
pub static KARTU: &[(&str, &str)] = &[
    ("Bulu di Pematang", "Nagamu pulang membawa sehelai bulu. Burung apa sebesar itu?"),
    ("Sandal Sebelah", "Ditemukan sandal kiri di atas awan. Pemiliknya pasti pincang pulangnya."),
    ("Kendi Retak", "Kendi tua berisi air yang masih dingin."),
    ("Lentera Kertas", "Ada tulisan anak-anak di lentera: cepat pulang, ya."),
    ("Jambu Liar", "Nagamu makan semua jambunya, lalu pura-pura tidak tahu."),
    ("Jejak Besar", "Jejak kaki di pasir, lebih besar dari lumbung padi."),
    ("Kerang Bernyanyi", "Kalau ditempel ke telinga, terdengar orang memanggil nama."),
    ("Peta Sobek", "Separuh peta. Separuhnya lagi mungkin sedang dikunyah kambing."),
    ("Tidur di Awan", "Nagamu ketiduran di awan dan bangun dalam keadaan basah."),
    ("Surat Botol", "Isinya: aku masih menyalakan lampu. Tidak ada nama."),
    ("Teman Baru", "Seekor kunang ikut pulang dan menolak pergi."),
    ("Genteng Emas", "Ternyata cuma genteng biasa yang kena cahaya sore. Tetap cantik."),
    ("Caping Tua", "Nenek Wulan bilang itu capingnya yang hilang dulu sekali."),
    ("Ubi Bakar", "Seorang petani berbagi ubi. Nagamu minta tambah dua kali."),
    ("Gong Kecil", "Gong seukuran piring. Bunyinya membuat naga menguap."),
    ("Layang Putus", "Layang-layang merah, benangnya digulung rapi oleh seseorang."),
    ("Batu Hangat", "Batu yang tetap hangat walau direndam semalaman."),
    ("Gambar Dinding", "Lukisan naga fajar di gua, dan anak kecil di punggungnya."),
    ("Hujan Ikan", "Puting beliung menjatuhkan ikan. Dapur desa sibuk sekali."),
    ("Kunci Tanpa Pintu", "Kuncinya disimpan saja. Siapa tahu pintunya menyusul."),
    ("Sisik Lama", "Sisik keemasan yang sangat tua. Bara menciumnya lama sekali."),
    ("Boneka Jerami", "Orang-orangan sawah itu dipeluk nagamu. Sekarang miring."),
    ("Bintang Jatuh", "Bukan bintang, tapi serpih kristal yang masih berkedip."),
    ("Resep Nenek", "Lontar berisi resep wedang jahe untuk naga masuk angin."),
    ("Perahu Kosong", "Perahu tertambat rapi, lampunya masih diisi minyak."),
    ("Nyanyian Lembah", "Nagamu ikut bernyanyi. Tolong jangan diulang."),
    ("Topeng Kecil", "Topeng mainan dari kayu. Di baliknya tertulis: punya Raka."),
    ("Bunga Malam", "Bunga yang mekar walau tidak ada matahari."),
    ("Kursi di Dermaga", "Satu kursi kecil menghadap laut. Ada bekas lilin di sampingnya."),
    ("Jalan Pulang", "Nagamu tersesat, lalu mengikuti lampu dapurmu sampai rumah."),
];
