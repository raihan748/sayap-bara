//! Ciri tiap pulau untuk benda yang dipakai bersama: warna daun, lapisan salju atau abu, dan bentuk awan.

pub struct CorakAwan {
    pub banyak: usize,
    pub tinggi: [f32; 2],
    pub lebar: [f32; 2],
    /// Pengali tinggi papan: di bawah 1 awan melebar pipih.
    pub pipih: f32,
    /// Jarak kosong di sekitar pusat peta, supaya awan rendah tidak menembus kampung.
    pub kosong: f32,
    /// Pengali warna; w adalah kadar asap (makin besar makin gelap di atas dan membara di bawah).
    pub warna: [f32; 4],
    /// Jumlah jenjang warna seperti motif megamendung; 0 berarti halus.
    pub jenjang: f32,
}

pub struct Corak {
    /// Warna daun muda dan tua; w kadar pewarnaan ulang dari terangnya saja.
    pub daun: [[f32; 4]; 2],
    /// Yang menumpuk di sisi atas atap dan tajuk; w ketebalannya.
    pub lapis: [f32; 4],
    pub awan: CorakAwan,
}

const fn awan(banyak: usize, tinggi: [f32; 2], lebar: [f32; 2], pipih: f32, kosong: f32, warna: [f32; 4], jenjang: f32) -> CorakAwan {
    CorakAwan { banyak, tinggi, lebar, pipih, kosong, warna, jenjang }
}

#[rustfmt::skip]
const CORAK: [Corak; 7] = [
    // Arunika: hijau tropis dan jati keemasan
    Corak { daun: [[0.50, 0.62, 0.60, 0.0], [0.86, 0.76, 0.58, 0.0]], lapis: [0.0; 4],
        awan: awan(64, [420.0, 760.0], [330.0, 980.0], 1.0, 0.0, [1.0, 1.0, 1.0, 0.0], 0.0) },
    // Gurun Kencana: daun berdebu, awan tipis dan tinggi
    Corak { daun: [[0.74, 0.74, 0.50, 0.45], [1.05, 0.86, 0.50, 0.45]], lapis: [0.62, 0.42, 0.22, 0.34],
        awan: awan(30, [640.0, 960.0], [620.0, 1500.0], 0.42, 0.0, [1.0, 0.95, 0.88, 0.0], 0.0) },
    // Laut Segara: kelapa segar, awan menara
    Corak { daun: [[0.46, 0.72, 0.48, 0.0], [0.86, 0.94, 0.50, 0.0]], lapis: [0.0; 4],
        awan: awan(64, [400.0, 700.0], [420.0, 1250.0], 1.22, 0.0, [1.0, 1.0, 1.0, 0.0], 0.0) },
    // Himawan: cemara gelap bersalju, awan memeluk lereng
    Corak { daun: [[0.30, 0.44, 0.44, 0.5], [0.52, 0.64, 0.56, 0.5]], lapis: [0.78, 0.86, 0.95, 0.80],
        awan: awan(64, [250.0, 600.0], [360.0, 1050.0], 0.70, 700.0, [0.95, 0.99, 1.03, 0.0], 0.0) },
    // Kawah Geni: daun hangus, langit berasap
    Corak { daun: [[0.46, 0.44, 0.36, 0.65], [0.98, 0.52, 0.26, 0.65]], lapis: [0.075, 0.068, 0.066, 0.42],
        awan: awan(64, [380.0, 700.0], [420.0, 1200.0], 0.95, 0.0, [0.62, 0.50, 0.47, 0.8], 0.0) },
    // Langit Mega: hijau giok, pulau dikepung lautan awan
    Corak { daun: [[0.48, 0.80, 0.62, 0.15], [0.98, 0.88, 0.58, 0.15]], lapis: [0.0; 4],
        awan: awan(64, [150.0, 660.0], [420.0, 1300.0], 0.85, 1500.0, [1.0, 0.98, 1.0, 0.0], 0.0) },
    // Arcapada: daun ungu dan emas, awan berjenjang seperti megamendung
    Corak { daun: [[0.58, 0.40, 0.92, 0.85], [1.35, 0.86, 0.34, 0.85]], lapis: [0.0; 4],
        awan: awan(56, [300.0, 720.0], [480.0, 1350.0], 0.62, 500.0, [0.86, 0.74, 1.04, 0.0], 5.0) },
];

pub fn corak(pulau: u8) -> &'static Corak {
    &CORAK[pulau.min(6) as usize]
}
