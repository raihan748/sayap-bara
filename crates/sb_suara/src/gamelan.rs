//! Pengurut nada gamelan. Murni: diberi jam dan keadaan, menghasilkan daftar nada.
use sb_kontrak::KeadaanMusik;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Alat {
    Saron,
    Bonang,
    Suling,
    Gong,
    Dawai,
    Pad,
    Dung,
    Tak,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Nada {
    /// Detik pada jam audio.
    pub waktu: f64,
    pub alat: Alat,
    pub frek: f32,
    pub keras: f32,
    pub panjang: f32,
    /// -1 kiri, 1 kanan.
    pub geser: f32,
}

// Laras dalam sen, lima nada per gembyang.
const SLENDRO: [f32; 5] = [0.0, 231.0, 474.0, 717.0, 955.0];
const NEM: [f32; 5] = [0.0, 120.0, 258.0, 675.0, 785.0];
const BARANG: [f32; 5] = [120.0, 258.0, 675.0, 785.0, 943.0];
const LIMA: [f32; 5] = [0.0, 120.0, 539.0, 675.0, 785.0];

/// Jeda dalam baris balungan.
const O: i8 = -99;

pub struct Tema {
    pub laras: [f32; 5],
    pub dasar: f32,
    /// Ketukan balungan per detik.
    pub tempo: f32,
    a: [i8; 16],
    b: [i8; 16],
    /// Lagu suling, satu nada tiap dua ketuk.
    lagu: [i8; 8],
}

const fn t(laras: [f32; 5], dasar: f32, tempo: f32, a: [i8; 16], b: [i8; 16], lagu: [i8; 8]) -> Tema {
    Tema { laras, dasar, tempo, a, b, lagu }
}

const TEMA: [Tema; 8] = [
    // 0 hangat
    t(SLENDRO, 262.0, 1.5, [2, 1, 2, 0, 2, 3, 2, 1, 3, 4, 3, 2, 1, 2, 1, 0], [5, 4, 3, 4, 5, 6, 5, 3, 4, 3, 2, 3, 1, 2, 1, 0], [5, 7, 6, 5, 3, 4, 2, 0]),
    // 1 megah berdebu
    t(BARANG, 220.0, 1.35, [0, O, 2, 3, 0, O, 3, 2, 4, 3, 2, 3, 1, 2, 1, 0], [3, 3, O, 4, 5, 5, O, 4, 3, 4, 2, 3, 1, 2, 1, 0], [5, 5, 8, 7, 5, 6, 3, 5]),
    // 2 mengalun
    t(SLENDRO, 233.0, 1.25, [0, 1, 2, 3, 2, 3, 4, 3, 5, 4, 3, 2, 3, 2, 1, 0], [2, 3, 4, 5, 4, 5, 6, 5, 4, 3, 4, 2, 3, 1, 2, 0], [2, 4, 5, 7, 6, 4, 3, 5]),
    // 3 jernih sunyi
    t(NEM, 330.0, 1.1, [0, O, 3, O, 4, O, 3, O, 2, O, 4, 3, 2, O, 0, O], [5, O, 4, O, 3, O, 2, O, 3, O, 1, 2, 1, O, 0, O], [8, O, 7, 5, O, 9, 8, 5]),
    // 4 menghentak
    t(LIMA, 247.0, 2.1, [0, 0, 3, 0, 4, 4, 3, 2, 0, 0, 3, 0, 1, 2, 1, 0], [5, 5, 3, 5, 6, 6, 5, 3, 4, 4, 2, 3, 1, 2, 1, 0], [5, 8, 5, 9, 8, 7, 6, 5]),
    // 5 melayang
    t(SLENDRO, 294.0, 1.3, [0, 2, 4, 2, 5, 4, 6, 4, 7, 6, 5, 4, 3, 4, 2, O], [1, 3, 5, 3, 6, 5, 7, 5, 4, 3, 2, 4, 1, 2, 0, O], [7, 9, 10, 8, 9, 7, 6, 5]),
    // 6 sendu
    t(NEM, 208.0, 1.15, [4, 3, 2, 1, 2, 1, 0, O, 2, 3, 4, 3, 2, 1, 0, O], [5, 6, 5, 4, 3, 4, 3, 2, 4, 3, 2, 1, 2, 0, 1, 0], [9, 8, 6, 5, 7, 6, 4, 5]),
    // 7 puncak menjelang fajar
    t(BARANG, 262.0, 1.6, [0, 2, 3, 5, 4, 3, 5, 7, 6, 5, 4, 3, 2, 3, 1, 0], [7, 6, 7, 5, 6, 5, 4, 3, 5, 4, 3, 2, 3, 2, 1, 0], [5, 7, 8, 10, 9, 8, 6, 5]),
];
/// Layar judul: pembukaan yang lapang.
const JUDUL: Tema = t(NEM, 262.0, 0.95, [0, O, 2, 3, 4, O, 3, O, 2, 3, 5, 4, 3, 2, 0, O], [5, O, 6, 5, 4, O, 3, O, 4, 3, 2, 1, 2, O, 0, O], [5, 8, 7, 9, 8, 6, 7, 5]);

pub fn tema(pulau: u8, judul: bool) -> &'static Tema {
    const AWAL: &Tema = &TEMA[0];
    if judul { &JUDUL } else { TEMA.get(pulau as usize % TEMA.len()).unwrap_or(AWAL) }
}

impl Tema {
    /// Derajat di luar 0..4 pindah gembyang.
    fn frek(&self, derajat: i8) -> f32 {
        let d = derajat as i32;
        let sen = self.laras.get(d.rem_euclid(5) as usize).copied().unwrap_or(0.0) + 1200.0 * d.div_euclid(5) as f32;
        self.dasar * (sen / 1200.0).exp2()
    }
}

/// Keras lapisan naik mulus antara dua nilai tegang.
fn halus(a: f32, b: f32, x: f32) -> f32 {
    let p = ((x - a) / (b - a)).clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

const BATAS_NADA: usize = 14;

pub struct Pengurut {
    acak: u32,
    /// Waktu ketuk berikutnya.
    t: f64,
    ketuk: u32,
    lagu: (u8, bool),
    tegang: f32,
    ulti: bool,
    dengung_lagi: f64,
    /// Waktu nada-nada terakhir, penjaga kepadatan.
    jejak: [f64; BATAS_NADA],
    urut: usize,
}

impl Pengurut {
    pub fn baru(benih: u32) -> Self {
        Pengurut { acak: benih | 1, t: 0.0, ketuk: 0, lagu: (255, false), tegang: 0.0, ulti: false, dengung_lagi: 0.0, jejak: [f64::NEG_INFINITY; BATAS_NADA], urut: 0 }
    }

    /// 0..1
    fn acak(&mut self) -> f32 {
        self.acak ^= self.acak << 13;
        self.acak ^= self.acak >> 17;
        self.acak ^= self.acak << 5;
        (self.acak >> 8) as f32 / (1 << 24) as f32
    }

    fn tulis(&mut self, keluar: &mut Vec<Nada>, n: Nada) {
        if n.keras < 0.01 {
            return;
        }
        if let Some(lama) = self.jejak.get_mut(self.urut)
            && n.waktu - *lama >= 1.0
        {
            *lama = n.waktu;
            self.urut = (self.urut + 1) % BATAS_NADA;
            keluar.push(n);
        }
    }

    /// Isi `keluar` dengan semua nada yang jatuh sebelum `sampai`.
    pub fn maju(&mut self, kini: f64, sampai: f64, k: &KeadaanMusik, keluar: &mut Vec<Nada>) {
        let kunci = (if k.judul { 0 } else { k.pulau }, k.judul);
        let th = tema(k.pulau, k.judul);
        // Sesudah tab tersembunyi jangan mengejar ketukan yang sudah lewat.
        if self.t < kini - 0.1 {
            self.t = kini + 0.05;
        }
        if kunci != self.lagu {
            self.lagu = kunci;
            self.ketuk = 0;
        }
        let lembut = 1.0 - 0.3 * k.malam.clamp(0.0, 1.0);
        let nada = |alat, waktu, frek, keras: f32, panjang, geser| Nada { waktu, alat, frek, keras: keras * lembut, panjang, geser };

        if k.ulti {
            if !self.ulti || kini >= self.dengung_lagi {
                for (d, geser) in [(-10, -0.4), (-7, 0.4)] {
                    self.tulis(keluar, nada(Alat::Pad, kini + 0.02, th.frek(d), 0.7, 2.2, geser));
                }
                self.dengung_lagi = kini + 1.6;
            }
            self.ulti = true;
            self.t = self.t.max(sampai);
            return;
        }
        if self.ulti {
            self.ulti = false;
            self.tulis(keluar, nada(Alat::Gong, kini + 0.05, th.frek(-10), 1.0, 4.0, 0.0));
            self.ketuk = self.ketuk.next_multiple_of(16);
            self.t = kini + 0.5;
        }

        // Dibatasi supaya jam yang rusak tidak membuat putaran tak berujung.
        for _ in 0..64 {
            if self.t >= sampai {
                break;
            }
            let bos = k.bos && !k.judul;
            let tujuan = if bos { 1.0 } else { k.tegang.clamp(0.0, 1.0) };
            let tempo = if bos { (th.tempo * 1.4).min(2.6) } else { th.tempo * (1.0 + 0.12 * self.tegang) };
            let ketuk = 1.0 / tempo as f64;
            self.tegang += (tujuan - self.tegang) * (ketuk as f32 * 0.6).min(1.0);
            self.ketukan(th, k, bos, ketuk, keluar, lembut);
            self.t += ketuk;
            self.ketuk = self.ketuk.wrapping_add(1);
        }
    }

    fn ketukan(&mut self, th: &Tema, k: &KeadaanMusik, bos: bool, ketuk: f64, keluar: &mut Vec<Nada>, lembut: f32) {
        let (kini, i, kalimat) = (self.t, (self.ketuk % 16) as usize, self.ketuk / 16);
        let judul = k.judul;
        let g = self.tegang;
        let malam = k.malam.clamp(0.0, 1.0);
        let (l_saron, l_bonang, l_kendang) = if judul { (0.8, 0.0, 0.0) } else { (halus(0.1, 0.4, g), halus(0.2, 0.45, g), halus(0.5, 0.7, g)) };
        let nada = |alat, waktu, frek, keras: f32, panjang, geser| Nada { waktu, alat, frek, keras: keras * lembut, panjang, geser };
        // Sesekali satu kalimat bernapas: saron, bonang, dan kendang diam.
        let napas = !bos && g < 0.8 && kalimat % 5 == 4;
        let buka = judul && self.ketuk < 4;

        if buka {
            if self.ketuk == 0 {
                self.tulis(keluar, nada(Alat::Gong, kini, th.frek(-10), 1.0, 4.0, 0.0));
                self.tulis(keluar, nada(Alat::Pad, kini, th.frek(-5), 0.5, 4.0, 0.0));
            }
            return;
        }

        let baris = if kalimat % 2 == 0 { &th.a } else { &th.b };
        let mut pokok = baris.get(i).copied().unwrap_or(O);
        if bos && pokok == O {
            pokok = baris.first().copied().unwrap_or(0);
        }

        if i % 8 == 0 {
            let akar = baris.get(i + 7).copied().filter(|d| *d != O).unwrap_or(0);
            let panjang = (ketuk * 8.0).min(4.0) as f32;
            self.tulis(keluar, nada(Alat::Pad, kini, th.frek(akar - 5), 0.35, panjang, -0.2));
            if self.acak() < 0.6 {
                let waktu = kini + ketuk * 0.5;
                let derajat = akar + 2 * (self.acak() * 2.0) as i8;
                self.tulis(keluar, nada(Alat::Dawai, waktu, th.frek(derajat), 0.3, 1.8, 0.35));
            }
        }

        // Suling: lagu pokok pada dua dari tiap tiga kalimat, dengan cengkok acak.
        if i % 2 == 0 && (judul || kalimat % 3 != 0 || g < 0.15) {
            let d = th.lagu.get((i / 2 + if kalimat % 4 >= 2 { 4 } else { 0 }) % 8).copied().unwrap_or(O);
            if d != O && self.acak() > 0.12 + 0.35 * malam {
                let frek = th.frek(d);
                let keras = 0.45 * (1.0 - 0.45 * g);
                if self.acak() < 0.25 {
                    self.tulis(keluar, nada(Alat::Suling, kini, th.frek(d + 1), keras * 0.6, 0.12, -0.15));
                    self.tulis(keluar, nada(Alat::Suling, kini + 0.14, frek, keras, (ketuk * 1.8) as f32 - 0.14, -0.15));
                } else {
                    self.tulis(keluar, nada(Alat::Suling, kini, frek, keras, (ketuk * 1.8) as f32, -0.15));
                }
            }
        }

        if !napas && pokok != O && (!judul || kalimat > 0 || i >= 8) {
            let tekan = if i % 4 == 3 { 1.0 } else { 0.8 };
            self.tulis(keluar, nada(Alat::Saron, kini, th.frek(pokok), 0.55 * l_saron * tekan, 1.4, 0.15));
        }

        if !napas && pokok != O {
            let atas = pokok + 5;
            if bos {
                // Imbal: dua bonang saling mengisi.
                for (j, d) in [(1, atas + 1), (3, atas + 2 * (self.acak() * 2.0) as i8)] {
                    self.tulis(keluar, nada(Alat::Bonang, kini + ketuk * j as f64 * 0.25, th.frek(d), 0.35, 0.5, if j == 1 { -0.5 } else { 0.5 }));
                }
            } else if self.acak() > 0.25 + 0.45 * malam {
                let hias = atas + [0, 0, 1, -1, 2].get((self.acak() * 5.0) as usize).copied().unwrap_or(0);
                self.tulis(keluar, nada(Alat::Bonang, kini + ketuk * 0.5, th.frek(hias), 0.3 * l_bonang, 0.7, -0.35));
                if g > 0.5 && self.acak() < 0.4 {
                    self.tulis(keluar, nada(Alat::Bonang, kini + ketuk * 0.75, th.frek(atas), 0.22 * l_bonang, 0.5, -0.35));
                }
            }
        }

        if !napas && l_kendang > 0.0 {
            let dung = if bos { i % 2 == 0 || i % 8 == 7 } else { i % 4 == 3 || i % 8 == 0 };
            let (alat, frek) = if dung { (Alat::Dung, 95.0) } else { (Alat::Tak, 800.0) };
            self.tulis(keluar, nada(alat, kini, frek, 0.55 * l_kendang, 0.35, 0.0));
            if bos || self.acak() < 0.3 {
                self.tulis(keluar, nada(Alat::Tak, kini + ketuk * 0.5, 800.0, 0.3 * l_kendang, 0.14, 0.2));
            }
        }

        if i == 15 {
            self.tulis(keluar, nada(Alat::Gong, kini, th.frek(-10), 0.8 * if judul { 1.0 } else { l_saron }, 4.0, 0.0));
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    fn main(k: KeadaanMusik, detik: f64, benih: u32) -> Vec<Nada> {
        let (mut p, mut v, mut t) = (Pengurut::baru(benih), Vec::new(), 0.0);
        while t < detik {
            p.maju(t, t + 0.2, &k, &mut v);
            t += 1.0 / 60.0;
        }
        v
    }

    fn dalam_laras(n: &Nada, th: &Tema) -> bool {
        matches!(n.alat, Alat::Dung | Alat::Tak) || {
            let sen = 1200.0 * (n.frek / th.dasar).log2();
            th.laras.iter().any(|c| ((sen - c + 600.0).rem_euclid(1200.0) - 600.0).abs() < 1.0)
        }
    }

    #[test]
    fn lima_menit_selalu_selaras_dan_tidak_sesak() {
        for pulau in 0..8 {
            for (judul, tegang, bos) in [(false, 1.0, true), (false, 1.0, false), (false, 0.4, false), (true, 0.0, false)] {
                let k = KeadaanMusik { pulau, judul, tegang, bos, ..Default::default() };
                let mut v = main(k, 300.0, 9);
                v.sort_by(|a, b| a.waktu.total_cmp(&b.waktu));
                assert!(v.len() > 300);
                assert!(v.iter().all(|n| dalam_laras(n, tema(pulau, judul)) && n.keras <= 1.0 && n.panjang > 0.0));
                assert!(v.windows(15).all(|w| w.last().zip(w.first()).is_some_and(|(b, a)| b.waktu - a.waktu >= 0.999)), "{pulau}");
            }
        }
    }

    #[test]
    fn lapisan_mengikuti_tegang_dan_tidak_berulang() {
        let v = main(KeadaanMusik::default(), 60.0, 3);
        assert!(v.iter().all(|n| matches!(n.alat, Alat::Suling | Alat::Pad | Alat::Dawai)));
        let v = main(KeadaanMusik { tegang: 1.0, ..Default::default() }, 200.0, 3);
        for a in [Alat::Saron, Alat::Bonang, Alat::Dung, Alat::Gong] {
            assert!(v.iter().any(|n| n.alat == a), "{a:?}");
        }
        let potong = |dari: f64| -> Vec<(Alat, i32)> { v.iter().filter(|n| n.waktu >= dari && n.waktu < dari + 20.0).map(|n| (n.alat, n.frek as i32)).collect() };
        assert_ne!(potong(10.0), potong(100.0));
    }

    #[test]
    fn ulti_menahan_lalu_gong_dan_tab_kembali() {
        let mut p = Pengurut::baru(1);
        let mut v = Vec::new();
        let mut k = KeadaanMusik { ulti: true, tegang: 1.0, ..Default::default() };
        p.maju(1.0, 1.2, &k, &mut v);
        assert!(!v.is_empty() && v.iter().all(|n| n.alat == Alat::Pad));
        v.clear();
        k.ulti = false;
        p.maju(2.0, 2.2, &k, &mut v);
        assert_eq!(v.first().map(|n| n.alat), Some(Alat::Gong));
        v.clear();
        p.maju(500.0, 500.2, &k, &mut v);
        assert!(v.len() < 14 && v.iter().all(|n| n.waktu >= 500.0));
    }
}
