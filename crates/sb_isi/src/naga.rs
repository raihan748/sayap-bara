//! 24 naga, urutannya sama dengan tabel DESAIN_GAME bagian 3.5 (Bara nomor 0).
use sb_kontrak::isi::JenisKeahlian::*;
use sb_kontrak::isi::Tubuh::*;
use sb_kontrak::isi::*;
use sb_kontrak::{SifatNaga, Unsur};

const fn s(laju: f32, belok: f32, angkat: f32, stamina: f32, nyawa: f32) -> SifatNaga {
    SifatNaga { laju, belok, angkat, stamina, nyawa }
}

const fn k(nama: &'static str, jenis: JenisKeahlian, jeda: f32, kuat: f32) -> Keahlian {
    Keahlian { nama, jenis, jeda, kuat }
}

const fn jinak(pulau: u8, nomor: u8) -> CaraDapat {
    CaraDapat::Jinak { pulau, nomor }
}

macro_rules! naga {
    ($($nama:literal, $unsur:ident, $tubuh:expr, $peran:literal, $sifat:expr, $serang:literal, $skala:literal,
       $warna:expr, $ahli:expr, $dapat:expr, $kisah:literal;)*) => {
        pub static NAGA: &[DataNaga] = &[$(DataNaga {
            nama: $nama, unsur: Unsur::$unsur, tubuh: $tubuh, peran: $peran, kisah: $kisah, sifat: $sifat,
            serang: $serang, skala: $skala, warna: $warna, keahlian: $ahli, dapat: $dapat,
        }),*];
    };
}

naga! {
    "Bara", Api, Klasik, "Seimbang", SifatNaga::BARA, 1.0, 1.0, [0xffffff, 0xffffff, 0xffb040],
        k("Bola Bara", Ledakan, 9.0, 1.0), CaraDapat::Awal,
        "Naga pertama yang memilihmu. Ia mendengus kalau kamu bangun kesiangan.";
    "Suluh", Api, Wyvern, "Penyerang lincah", s(1.12, 1.18, 1.0, 0.95, 0.85), 1.15, 0.95, [0xff8a2a, 0xffc45a, 0xfff08a],
        k("Kunang Pemburu", PeluruPencari, 8.0, 0.9), jinak(0, 0),
        "Dulu ia obor kecil penjaga pematang. Sekarang apinya tidak mau diam.";
    "Lahar", Api, Kolosal, "Tahan pukul", s(0.84, 0.82, 0.92, 1.1, 1.3), 1.2, 1.35, [0x4a1c14, 0xa8321a, 0xff5a10],
        k("Muntahan Kawah", Ledakan, 13.0, 1.6), CaraDapat::Misi(29),
        "Tidur di kawah seperti di kasur. Pandai besi tua memanggilnya si Tungku.";
    "Beku", Es, Klasik, "Tahan pukul", s(0.92, 0.94, 1.0, 1.05, 1.22), 1.0, 1.0, [0x9fd8f0, 0xd8f4ff, 0x66e0ff],
        k("Napas Truntum", Beku, 11.0, 1.1), CaraDapat::Misi(23),
        "Ia menjaga pendaki yang tersesat sampai nyanyian mereka habis. Ia masih hafal lagunya.";
    "Embun", Es, Amfiter, "Penyembuh", s(1.02, 1.06, 1.15, 1.18, 0.92), 0.82, 1.05, [0xc8f2e4, 0x8fe0d0, 0xeafffa],
        k("Embun Pagi", Sembuh, 12.0, 1.3), jinak(3, 0),
        "Bulunya selalu basah oleh embun. Luka kecil sembuh kalau disentuhnya.";
    "Gletser", Es, Kolosal, "Pengendali", s(0.8, 0.8, 0.86, 1.25, 1.28), 1.08, 1.35, [0x4f7fae, 0xa8d0ee, 0xbfefff],
        k("Longsor Kecil", Beku, 14.0, 1.5), jinak(3, 1),
        "Jalannya pelan, marahnya juga pelan. Tapi kalau sudah marah, gunung ikut turun.";
    "Guntur", Petir, Klasik, "Penyerang berantai", s(1.08, 1.0, 0.98, 1.0, 1.02), 1.18, 1.0, [0x3a3c78, 0x6a62c0, 0xffe94a],
        k("Sambar Berantai", Rantai, 10.0, 1.2), jinak(5, 0),
        "Suaranya paling keras di langit. Diam-diam ia takut kalau ditinggal sendirian.";
    "Kilat", Petir, Wyvern, "Tercepat", s(1.3, 1.14, 0.95, 0.9, 0.8), 1.05, 0.95, [0xf4d436, 0xfff0a0, 0x9ae8ff],
        k("Terjang Kilat", Terjang, 8.0, 1.0), jinak(2, 0),
        "Lahir di tiang kapal saat badai. Ia sampai sebelum kamu selesai menyebut namanya.";
    "Halilintar", Petir, Ular, "Penguasa area", s(1.1, 0.9, 1.08, 1.04, 0.98), 1.22, 1.12, [0x25548c, 0x3fa0d8, 0xd6fbff],
        k("Jejak Menyambar", Rantai, 12.0, 1.4), jinak(5, 1),
        "Meliuk di antara awan seperti tinta di air. Bekas lewatnya masih berdesis.";
    "Bayu", Angin, Klasik, "Paling gesit", s(1.16, 1.3, 1.12, 1.08, 0.86), 0.98, 1.0, [0x3f9c8c, 0x9ce4d0, 0xeaffd8],
        k("Pusaran Mega", Terjang, 9.0, 0.9), CaraDapat::Misi(35),
        "Ia yang menerbangkan caping Nenek Wulan setiap sore. Belum pernah minta maaf.";
    "Layang", Angin, Amfiter, "Pengacau", s(1.06, 1.24, 1.22, 1.0, 0.84), 0.92, 1.05, [0xd8426a, 0xf6b23c, 0xfff6c0],
        k("Lilit Gelasan", Hisap, 11.0, 1.0), jinak(5, 2),
        "Anak-anak desa mengiranya layangan putus. Ia tidak keberatan dikejar.";
    "Puyuh", Angin, Pari, "Pengumpul", s(0.96, 1.1, 1.3, 1.22, 0.96), 0.88, 1.15, [0x6c7f9a, 0xb4c8dc, 0x8affe0],
        k("Seret Puting", Hisap, 10.0, 1.3), jinak(5, 3),
        "Ia suka mengumpulkan barang jatuh dari langit. Sandal sebelah pun disimpan.";
    "Fajar", Cahaya, Klasik, "Serba kuat", s(1.15, 1.12, 1.12, 1.15, 1.15), 1.3, 1.08, [0xfff1c4, 0xffb0a0, 0xffd75a],
        k("Mekar Fajar", Ledakan, 12.0, 1.5), CaraDapat::Misi(41),
        "Lahir dari cahaya pertama setelah malam yang panjang. Hangatnya seperti dapur pagi.";
    "Senja", Cahaya, Amfiter, "Pelindung", s(1.0, 1.08, 1.18, 1.12, 1.12), 0.95, 1.05, [0xffa45c, 0x9a5aa8, 0xffe2a0],
        k("Lentera Penjaga", Perisai, 12.0, 1.3), CaraDapat::Misi(39),
        "Menetas di pangkuanmu di Himawan. Ia masih mencari bau tanganmu sebelum tidur.";
    "Kencana", Cahaya, Ular, "Penguat", s(0.98, 0.96, 1.1, 1.2, 1.04), 0.96, 1.1, [0xe0a828, 0xffd870, 0xfff6d0],
        k("Gema Gong", Perisai, 11.0, 1.1), jinak(1, 0),
        "Melingkar di candi terkubur, menghitung ketukan gamelan yang sudah lama diam.";
    "Arang", Bayangan, Klasik, "Pembunuh senyap", s(1.2, 1.16, 1.0, 0.96, 0.88), 1.35, 1.0, [0x201c24, 0x3c2838, 0xff6a3a],
        k("Sergap Retak", Terjang, 10.0, 1.6), CaraDapat::Misi(40),
        "Naga yang menemani Raka di balik topeng. Ia menunggu Raka pulang, sama seperti kamu.";
    "Wengi", Bayangan, Wyvern, "Pelemah", s(1.14, 1.22, 1.04, 0.92, 0.82), 1.12, 0.95, [0x2a2458, 0x5a3c8c, 0xb690ff],
        k("Tirai Wayang", Hisap, 13.0, 0.9), jinak(4, 0),
        "Sisiknya bertambal seperti kain tua. Ia paling suka jadi bayangan di dinding.";
    "Kala", Bayangan, Kolosal, "Raksasa", s(0.95, 0.85, 1.05, 1.3, 1.3), 1.32, 1.35, [0x141020, 0x2c1c40, 0xffc238],
        k("Telan Cahaya", Hisap, 14.0, 1.6), CaraDapat::Rahasia,
        "Dulu namanya Kala Fajar, penjaga yang kehabisan cahaya. Sekarang ia boleh istirahat.";
    "Watu", Tanah, Kolosal, "Zirah", s(0.82, 0.83, 0.88, 1.08, 1.3), 1.05, 1.35, [0x7c7468, 0xa89478, 0x7ce0b0],
        k("Zirah Candi", Perisai, 14.0, 1.6), CaraDapat::Misi(11),
        "Penjaga candi mengelus lehernya setiap pagi, meski lupa namanya. Watu tidak lupa.";
    "Rimba", Tanah, Klasik, "Penjerat", s(0.97, 1.02, 1.05, 1.14, 1.1), 0.95, 1.0, [0x3c7a3a, 0x8cb848, 0xd8ff70],
        k("Jerat Akar", Rantai, 11.0, 0.9), CaraDapat::Misi(5),
        "Terjebak di dalam beringin yang murka. Setelah bebas, ia masih membawa tunas di tanduknya.";
    "Gading", Tanah, Wyvern, "Pemecah zirah", s(1.04, 1.04, 0.92, 0.98, 1.06), 1.28, 0.95, [0xefe4c8, 0xc8a878, 0xffcf80],
        k("Tanduk Purba", Ledakan, 11.0, 1.3), jinak(1, 1),
        "Ia menggali tulang leluhurnya di ngarai, lalu menatanya rapi. Jangan diacak.";
    "Segara", Air, Pari, "Pendorong", s(1.08, 0.98, 1.24, 1.2, 1.0), 1.0, 1.15, [0x1c6a94, 0x48c0c8, 0xe0fff4],
        k("Dorong Ombak", Terjang, 10.0, 1.2), CaraDapat::Misi(17),
        "Ia mengantar pelaut pulang di punggung ombak. Satu kapal belum sempat ia antar.";
    "Karang", Air, Kolosal, "Pembalik serangan", s(0.86, 0.88, 0.95, 1.16, 1.26), 0.9, 1.35, [0xc85a60, 0x2c8c88, 0xffb8a0],
        k("Cangkang Karang", Perisai, 13.0, 1.4), jinak(2, 1),
        "Ikan kecil tinggal di sela zirahnya. Ia terbang hati-hati supaya mereka tidak jatuh.";
    "Palung", Air, Ular, "Pemburu", s(1.12, 0.93, 1.02, 1.24, 0.94), 1.24, 1.12, [0x0e2c48, 0x1c5878, 0x50f0ff],
        k("Taring Palung", PeluruPencari, 10.0, 1.4), jinak(4, 1),
        "Pernah menyelam sampai tidak ada cahaya. Karena itu ia tidak takut gelap.";
}
