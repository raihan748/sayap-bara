//! Tujuh pulau. Unsur musuh selalu bisa dilawan naga yang sudah bisa didapat saat itu.
use sb_kontrak::Unsur;
use sb_kontrak::isi::JenisMusuh::*;
use sb_kontrak::isi::*;

pub static PULAU: &[DataPulau] = &[
    DataPulau {
        nama: "Arunika",
        kalimat: "Sawah berundak dan sungai, menunggu pagi yang tidak datang.",
        adat: "Joglo dan pendopo dari Jawa; penjor dan meru dari Bali.",
        unsur: Unsur::Es,
        level: 2,
        musuh: &[Bayang, Kembar, Pelontar],
        bos: 0,
    },
    DataPulau {
        nama: "Gurun Kencana",
        kalimat: "Ngarai emas, candi terkubur, dan pasir yang menyimpan petir.",
        adat: "Rumah menara dan kubur batu dari Sumba; candi dari Jawa Kuno.",
        unsur: Unsur::Petir,
        level: 7,
        musuh: &[Bayang, Kembar, Pelontar, Perisai, Kawanan],
        bos: 1,
    },
    DataPulau {
        nama: "Laut Segara",
        kalimat: "Karang tinggi, kapal karam, dan lampu yang masih berkedip.",
        adat: "Rumah panggung Bugis, kampung laut Bajo, dan perahu pinisi dari Sulawesi.",
        unsur: Unsur::Air,
        level: 12,
        musuh: &[Bayang, Pelontar, Penyelam, Kawanan, Pengikat, Ubur],
        bos: 2,
    },
    DataPulau {
        nama: "Himawan",
        kalimat: "Tebing es dan aurora. Gema lagu lama belum berhenti.",
        adat: "Honai di dalam halaman berpagar, dari Pegunungan Tengah Papua.",
        unsur: Unsur::Es,
        level: 16,
        musuh: &[Bayang, Kembar, Perisai, Penyelam, Pengikat, Penyanyi, Ranjau],
        bos: 3,
    },
    DataPulau {
        nama: "Kawah Geni",
        kalimat: "Gunung api berderet, hujan abu, dan satu tungku yang tidak padam.",
        adat: "Rumah gadang Minangkabau dan rumah bolon Batak Toba, dari Sumatra.",
        unsur: Unsur::Api,
        level: 20,
        musuh: &[Pelontar, Perisai, Penyelam, Kawanan, Penyanyi, Cermin, Penelan, Ranjau],
        bos: 4,
    },
    DataPulau {
        nama: "Langit Mega",
        kalimat: "Pulau melayang di atas badai, tempat angin punya jalan sendiri.",
        adat: "Tongkonan Toraja menghadap utara; lamin dan burung enggang dari Dayak.",
        unsur: Unsur::Angin,
        level: 24,
        musuh: &[Kembar, Penyelam, Kawanan, Pengikat, Penyanyi, Cermin, Penelan, Ubur, PariInduk],
        bos: 5,
    },
    DataPulau {
        nama: "Arcapada",
        kalimat: "Pulau pecah yang dirantai, di bawah malam yang tidak selesai.",
        adat: "Kelir, gunungan, dan wayang kulit: panggung lama tanah Jawa.",
        unsur: Unsur::Bayangan,
        level: 28,
        musuh: &[Bayang, Kembar, Perisai, Penyelam, Kawanan, Pengikat, Penyanyi, Cermin, Penelan, Topeng, PariInduk],
        bos: 6,
    },
];
