//! Menerjemahkan papan ketik, mouse, jari, dan gamepad menjadi `Masukan`. Tidak menyentuh browser supaya bisa diuji.
use sb_kontrak::Masukan;
use sb_kontrak::hitung::redam;

/// Perintah sekali tekan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aksi {
    Darat,
    Putar,
    Jeda,
    Keahlian,
    /// Slot formasi 0..3.
    Ganti(u8),
    Menu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alat {
    PapanKetik,
    Sentuh,
    Gamepad,
}

/// Tombol di layar sentuh. Urutannya sama dengan `data-tombol` di index.html.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tombol {
    Kepak,
    Tukik,
    Putar,
    Darat,
    Sembur,
    Keahlian,
    Ulti,
    Menu,
    Naga(u8),
}

impl Tombol {
    pub fn dari(nama: &str) -> Option<Self> {
        Some(match nama {
            "kepak" => Self::Kepak,
            "tukik" => Self::Tukik,
            "putar" => Self::Putar,
            "darat" => Self::Darat,
            "sembur" => Self::Sembur,
            "keahlian" => Self::Keahlian,
            "ulti" => Self::Ulti,
            "menu" => Self::Menu,
            "naga1" => Self::Naga(0),
            "naga2" => Self::Naga(1),
            "naga3" => Self::Naga(2),
            _ => return None,
        })
    }

    /// Perintah sekali tekan milik tombol ini.
    fn aksi(self) -> Option<Aksi> {
        Some(match self {
            Self::Darat => Aksi::Darat,
            Self::Putar => Aksi::Putar,
            Self::Keahlian => Aksi::Keahlian,
            Self::Menu => Aksi::Menu,
            Self::Naga(n) => Aksi::Ganti(n),
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Letak {
    pub tombol: Tombol,
    pub x: f32,
    pub y: f32,
    pub jari: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Guna {
    Tongkat,
    Lihat,
    Tombol(Tombol),
}

#[derive(Clone, Copy, Debug)]
struct Jari {
    id: i32,
    guna: Guna,
    x: f32,
    y: f32,
}

/// Jarak jempol dari pusat tongkat untuk kemudi penuh, dalam piksel CSS.
pub const JANGKAU: f32 = 54.0;

pub struct Kendali {
    pub alat: Alat,
    pub letak: Vec<Letak>,
    pub layar: (f32, f32),
    /// Kemudi mouse tanpa menahan tombol.
    pub kemudi_mouse: bool,
    ditekan: Vec<String>,
    jari: Vec<Jari>,
    /// Pusat tongkat dan simpangannya -1..1.
    tongkat: Option<([f32; 2], [f32; 2])>,
    mouse: [f32; 2],
    kemudi: bool,
    intip: bool,
    sembur: bool,
    halus: [f32; 2],
    lihat: [f32; 2],
    aksi: Vec<Aksi>,
    gamepad: Masukan,
    gamepad_ulti: bool,
    gamepad_lalu: u32,
    /// Menu terbuka: papan ketik milik menu, kecuali tombol untuk menutupnya.
    pub di_menu: bool,
}

impl Default for Kendali {
    fn default() -> Self {
        Self {
            alat: Alat::PapanKetik,
            letak: vec![],
            layar: (1.0, 1.0),
            kemudi_mouse: false,
            ditekan: vec![],
            jari: vec![],
            tongkat: None,
            mouse: [0.0; 2],
            kemudi: false,
            intip: false,
            sembur: false,
            halus: [0.0; 2],
            lihat: [0.0; 2],
            aksi: vec![],
            gamepad: Masukan::default(),
            gamepad_ulti: false,
            gamepad_lalu: 0,
            di_menu: false,
        }
    }
}

fn zona_mati(v: f32, mati: f32) -> f32 {
    if v.is_finite() && v.abs() > mati { v.signum() * ((v.abs() - mati) / (1.0 - mati)).min(1.0) } else { 0.0 }
}

impl Kendali {
    /// Mengembalikan benar bila tombol dipakai permainan, supaya halaman tidak ikut bergulir.
    pub fn kunci(&mut self, kode: &str, turun: bool, ulang: bool) -> bool {
        const DIPAKAI: [&str; 26] = [
            "KeyW", "KeyA", "KeyS", "KeyD", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Space", "ShiftLeft", "ShiftRight", "KeyC", "KeyX", "KeyE", "KeyQ", "KeyT", "Escape", "KeyP", "KeyF", "KeyR", "KeyG", "Digit1", "Digit2", "Digit3", "Tab", "KeyM",
        ];
        if !DIPAKAI.contains(&kode) || (turun && self.di_menu && !matches!(kode, "Escape" | "KeyM")) {
            return false;
        }
        if !turun {
            self.ditekan.retain(|k| k != kode);
            return true;
        }
        self.alat = Alat::PapanKetik;
        if ulang || self.tahan(kode) {
            return true;
        }
        self.ditekan.push(kode.into());
        match kode {
            "KeyE" => self.aksi.push(Aksi::Darat),
            "KeyQ" => self.aksi.push(Aksi::Putar),
            "Escape" | "KeyP" => self.aksi.push(Aksi::Jeda),
            "KeyR" => self.aksi.push(Aksi::Keahlian),
            "Digit1" => self.aksi.push(Aksi::Ganti(0)),
            "Digit2" => self.aksi.push(Aksi::Ganti(1)),
            "Digit3" => self.aksi.push(Aksi::Ganti(2)),
            "Tab" | "KeyM" => self.aksi.push(Aksi::Menu),
            "KeyT" => self.kemudi_mouse = !self.kemudi_mouse,
            _ => {}
        }
        true
    }

    fn tahan(&self, kode: &str) -> bool {
        self.ditekan.iter().any(|k| k == kode)
    }

    /// Tombol mouse: 0 kiri menyembur, 1 tengah melihat sekeliling, 2 kanan mengemudi.
    pub fn mouse_tombol(&mut self, tombol: i16, turun: bool, x: f32, y: f32) {
        self.alat = Alat::PapanKetik;
        self.mouse = [x, y];
        if turun && tombol == 0 && let Some(a @ (Aksi::Menu | Aksi::Ganti(_))) = self.terdekat(x, y, 1.0).and_then(Tombol::aksi) {
            self.aksi.push(a);
            return;
        }
        match tombol {
            0 => self.sembur = turun,
            1 => self.intip = turun,
            2 => self.kemudi = turun,
            _ => {}
        }
    }

    pub fn mouse_geser(&mut self, x: f32, y: f32) {
        if self.intip {
            self.lihat[0] += (x - self.mouse[0]) * 0.0052;
            self.lihat[1] += (y - self.mouse[1]) * 0.004;
        }
        self.mouse = [x, y];
    }

    fn terdekat(&self, x: f32, y: f32, longgar: f32) -> Option<Tombol> {
        self.letak
            .iter()
            .map(|l| ((x - l.x).hypot(y - l.y) / l.jari.max(1.0), l.tombol))
            .filter(|(d, _)| *d < longgar)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, t)| t)
    }

    pub fn jari_turun(&mut self, id: i32, x: f32, y: f32) {
        self.alat = Alat::Sentuh;
        self.jari_naik(id);
        let guna = if let Some(t) = self.terdekat(x, y, 1.28) {
            self.aksi.extend(t.aksi());
            Guna::Tombol(t)
        } else if x < self.layar.0 * 0.46 && self.tongkat.is_none() {
            self.tongkat = Some(([x, y], [0.0; 2]));
            Guna::Tongkat
        } else {
            Guna::Lihat
        };
        self.jari.push(Jari { id, guna, x, y });
    }

    pub fn jari_geser(&mut self, id: i32, x: f32, y: f32) {
        let Some(k) = self.jari.iter().position(|j| j.id == id) else { return };
        let j = self.jari[k];
        match j.guna {
            Guna::Tongkat => {
                if let Some((pusat, simpang)) = &mut self.tongkat {
                    let (mut dx, mut dy) = ((x - pusat[0]) / JANGKAU, (y - pusat[1]) / JANGKAU);
                    let l = dx.hypot(dy);
                    if l > 1.0 {
                        (dx, dy) = (dx / l, dy / l);
                    }
                    if l > 1.5 {
                        // jempol keluar jauh: pusat tongkat ikut supaya arah balik tetap cepat
                        *pusat = [x - dx * JANGKAU * 1.5, y - dy * JANGKAU * 1.5];
                    }
                    *simpang = [dx, dy];
                }
            }
            Guna::Lihat => {
                self.lihat[0] += (x - j.x) * 0.0052;
                self.lihat[1] += (y - j.y) * 0.004;
            }
            // jempol boleh meluncur antara kepak dan tukik
            Guna::Tombol(Tombol::Kepak | Tombol::Tukik) => {
                if let Some(t @ (Tombol::Kepak | Tombol::Tukik)) = self.terdekat(x, y, 1.45) {
                    self.jari[k].guna = Guna::Tombol(t);
                }
            }
            Guna::Tombol(_) => {}
        }
        (self.jari[k].x, self.jari[k].y) = (x, y);
    }

    pub fn jari_naik(&mut self, id: i32) {
        if self.jari.iter().any(|j| j.id == id && matches!(j.guna, Guna::Tongkat)) {
            self.tongkat = None;
        }
        self.jari.retain(|j| j.id != id);
    }

    pub fn tongkat(&self) -> Option<([f32; 2], [f32; 2])> {
        self.tongkat
    }

    pub fn tombol_ditekan(&self, t: Tombol) -> bool {
        self.jari.iter().any(|j| matches!(j.guna, Guna::Tombol(k) if k == t))
    }

    /// Susunan tombol "standard" dari Gamepad API.
    pub fn gamepad(&mut self, sumbu: &[f32], tombol: u32, dt: f32) {
        let s = |i: usize| zona_mati(sumbu.get(i).copied().unwrap_or(0.0), 0.14);
        let b = |i: u32| tombol & (1 << i) != 0;
        let baru = tombol & !self.gamepad_lalu;
        self.gamepad_lalu = tombol;
        if tombol != 0 || (0..4).any(|i| s(i) != 0.0) {
            self.alat = Alat::Gamepad;
        }
        for (i, a) in [(2, Aksi::Darat), (5, Aksi::Putar), (9, Aksi::Jeda), (4, Aksi::Keahlian), (8, Aksi::Menu), (14, Aksi::Ganti(0)), (12, Aksi::Ganti(1)), (15, Aksi::Ganti(2))] {
            if baru & (1 << i) != 0 {
                self.aksi.push(a);
            }
        }
        self.gamepad = Masukan { x: s(0), y: -s(1), lihat_x: s(2) * 2.4 * dt, lihat_y: s(3) * 1.6 * dt, kepak: b(0), tukik: b(1), sembur: b(7), rem: b(6), belakang: b(11) };
        self.gamepad_ulti = b(3);
    }

    pub fn gamepad_lepas(&mut self) {
        self.gamepad = Masukan::default();
        self.gamepad_ulti = false;
        self.gamepad_lalu = 0;
    }

    /// Lepaskan semuanya, misalnya saat jendela kehilangan fokus.
    pub fn bersihkan(&mut self) {
        self.ditekan.clear();
        self.jari.clear();
        self.tongkat = None;
        self.kemudi = false;
        self.intip = false;
        self.sembur = false;
        self.gamepad_ulti = false;
        self.halus = [0.0; 2];
        self.lihat = [0.0; 2];
        self.aksi.clear();
        self.gamepad = Masukan::default();
    }

    pub fn aksi(&mut self) -> Vec<Aksi> {
        std::mem::take(&mut self.aksi)
    }

    /// Tombol pamungkas sedang ditahan.
    pub fn ulti(&self) -> bool {
        self.tahan("KeyG") || self.tombol_ditekan(Tombol::Ulti) || self.gamepad_ulti
    }

    pub fn ambil(&mut self, dt: f32, di_tanah: bool) -> Masukan {
        let sumbu = |a: [&str; 2], b: [&str; 2]| {
            let k = |p: [&str; 2]| if p.iter().any(|c| self.tahan(c)) { 1.0 } else { 0.0 };
            k(a) - k(b)
        };
        let mau = [sumbu(["KeyD", "ArrowRight"], ["KeyA", "ArrowLeft"]), sumbu(["KeyW", "ArrowUp"], ["KeyS", "ArrowDown"])];
        for (h, m) in self.halus.iter_mut().zip(mau) {
            *h = redam(*h, m, 9.0, dt);
            if m == 0.0 && h.abs() < 0.02 {
                *h = 0.0;
            }
        }
        let [mut x, mut y] = self.halus;
        if let Some((_, [dx, dy])) = self.tongkat {
            let d = zona_mati(dx, 0.1);
            (x, y) = (d.signum() * d.abs().powf(1.25), -zona_mati(dy, 0.1));
        } else if self.alat == Alat::PapanKetik && (self.kemudi || self.kemudi_mouse) && !di_tanah {
            let (w, h) = self.layar;
            let l = |v: f32| zona_mati(v, 0.07).abs().powf(1.2) * v.signum();
            if mau[0] == 0.0 {
                x = l((self.mouse[0] - w / 2.0) / (w * 0.34).max(1.0));
            }
            if mau[1] == 0.0 {
                y = -l((self.mouse[1] - h / 2.0) / (h * 0.4).max(1.0));
            }
        }
        let g = self.gamepad;
        let [lx, ly] = std::mem::take(&mut self.lihat);
        Masukan {
            x: x + g.x,
            y: y + g.y,
            lihat_x: lx + g.lihat_x,
            lihat_y: ly + g.lihat_y,
            kepak: self.tahan("Space") || self.tombol_ditekan(Tombol::Kepak) || g.kepak,
            tukik: self.tahan("ShiftLeft") || self.tahan("ShiftRight") || self.tombol_ditekan(Tombol::Tukik) || g.tukik,
            sembur: self.sembur || self.tahan("KeyF") || self.tombol_ditekan(Tombol::Sembur) || g.sembur,
            rem: self.tahan("KeyX") || g.rem,
            belakang: self.tahan("KeyC") || g.belakang,
        }
        .bersih()
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn sentuh() -> Kendali {
        Kendali {
            layar: (740.0, 360.0),
            letak: vec![Letak { tombol: Tombol::Kepak, x: 680.0, y: 300.0, jari: 47.0 }, Letak { tombol: Tombol::Tukik, x: 580.0, y: 310.0, jari: 36.0 }, Letak { tombol: Tombol::Darat, x: 690.0, y: 190.0, jari: 28.0 }],
            ..Default::default()
        }
    }

    fn lama(k: &mut Kendali) -> Masukan {
        (0..60).map(|_| k.ambil(DT, false)).last().unwrap()
    }

    #[test]
    fn papan_ketik_mengemudi_dan_berhenti_saat_dilepas() {
        let mut k = Kendali::default();
        assert!(k.kunci("KeyD", true, false) && k.kunci("Space", true, false) && !k.kunci("KeyZ", true, false));
        let m = lama(&mut k);
        assert!(m.x > 0.99 && m.y == 0.0 && m.kepak);
        k.kunci("KeyD", false, false);
        k.kunci("Space", false, false);
        assert_eq!(lama(&mut k), Masukan::default());
    }

    #[test]
    fn menahan_tombol_hanya_memberi_satu_perintah() {
        let mut k = Kendali::default();
        k.kunci("KeyE", true, false);
        k.kunci("KeyE", true, true);
        k.kunci("KeyE", true, false);
        assert_eq!(k.aksi(), [Aksi::Darat]);
        assert!(k.aksi().is_empty());
    }

    #[test]
    fn dua_jempol_bekerja_bersamaan() {
        let mut k = sentuh();
        k.jari_turun(1, 100.0, 250.0);
        k.jari_geser(1, 100.0 + JANGKAU, 250.0);
        k.jari_turun(2, 676.0, 296.0);
        let m = k.ambil(DT, false);
        assert!(m.x > 0.99 && m.kepak && !m.tukik && k.alat == Alat::Sentuh);
        // meluncur dari kepak ke tukik tanpa mengangkat jempol
        k.jari_geser(2, 584.0, 312.0);
        let m = k.ambil(DT, false);
        assert!(!m.kepak && m.tukik);
        k.jari_naik(1);
        k.jari_naik(2);
        assert_eq!(k.ambil(DT, false), Masukan::default());
    }

    #[test]
    fn geser_di_kanan_melihat_sekeliling_dan_habis_sekali_pakai() {
        let mut k = sentuh();
        k.jari_turun(5, 450.0, 80.0);
        k.jari_geser(5, 550.0, 80.0);
        assert!((k.ambil(DT, false).lihat_x - 0.52).abs() < 1e-4);
        assert_eq!(k.ambil(DT, false).lihat_x, 0.0);
    }

    #[test]
    fn kehilangan_fokus_melepas_semua() {
        let mut k = sentuh();
        k.kunci("ShiftLeft", true, false);
        k.jari_turun(1, 100.0, 250.0);
        k.jari_geser(1, 10.0, 250.0);
        k.gamepad(&[1.0, 0.0, 0.0, 0.0], 1, DT);
        k.bersihkan();
        assert_eq!(k.ambil(DT, false), Masukan::default());
        // jari lama yang masih menempel tidak menghidupkan apa pun
        k.jari_geser(1, 200.0, 250.0);
        k.jari_naik(1);
        assert_eq!(k.ambil(DT, false), Masukan::default());
    }

    #[test]
    fn gamepad_rusak_tidak_merusak_masukan() {
        let mut k = Kendali::default();
        k.gamepad(&[f32::NAN, 0.05], 0, DT);
        assert_eq!(k.ambil(DT, false), Masukan::default());
        k.gamepad(&[-1.0, -1.0, 0.0, 0.0], 1 | 1 << 2, DT);
        let m = k.ambil(DT, false);
        assert!(m.x == -1.0 && m.y == 1.0 && m.kepak);
        assert_eq!(k.aksi(), [Aksi::Darat]);
        // tombol yang tetap ditahan bukan tekanan baru
        k.gamepad(&[0.0; 4], 1 << 2, DT);
        assert!(k.aksi().is_empty());
    }
}
