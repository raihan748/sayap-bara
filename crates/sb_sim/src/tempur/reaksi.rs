//! Kerusakan, delapan reaksi unsur, dan rupa sesaat yang menyertainya.
use super::{Dunia, arah_acak, bunyi, butir, warna};
use glam::{Quat, Vec3};
use sb_kontrak::Unsur;
use sb_kontrak::bunyi::Bunyi;
use sb_kontrak::isi::{JenisMusuh, WujudBos};
use sb_kontrak::tampil::{Gambar, Papan, Sinar, Sosok};
use sb_kontrak::tempur::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Reaksi {
    Uap,
    Kobaran,
    Sengatan,
    BekuTotal,
    Lumpur,
    Badai,
    Magnet,
    Gerhana,
}

fn pasangan(a: Unsur, b: Unsur) -> Option<Reaksi> {
    use Unsur::*;
    let ada = |x, y| (a == x && b == y) || (a == y && b == x);
    Some(match () {
        _ if ada(Api, Es) => Reaksi::Uap,
        _ if ada(Api, Angin) => Reaksi::Kobaran,
        _ if ada(Petir, Air) => Reaksi::Sengatan,
        _ if ada(Es, Air) => Reaksi::BekuTotal,
        _ if ada(Tanah, Air) => Reaksi::Lumpur,
        _ if ada(Petir, Angin) => Reaksi::Badai,
        _ if ada(Tanah, Petir) => Reaksi::Magnet,
        _ if ada(Cahaya, Bayangan) => Reaksi::Gerhana,
        _ => return None,
    })
}

#[derive(Clone, Copy)]
enum Rupa {
    Mandala,
    Cincin,
    Sinar,
    /// Sang Gerhana yang kenyang: memejamkan mata, turun pelan, lalu memudar.
    Tidur,
}

pub(crate) struct Efek {
    rupa: Rupa,
    unsur: Unsur,
    pos: Vec3,
    ke: Vec3,
    jari: f32,
    t: f32,
    umur: f32,
}

impl Efek {
    pub fn mandala(unsur: Unsur, pos: Vec3, jari: f32, umur: f32) -> Self {
        Self { rupa: Rupa::Mandala, unsur, pos, ke: pos, jari, t: 0.0, umur }
    }
    pub fn cincin(unsur: Unsur, pos: Vec3, jari: f32, umur: f32) -> Self {
        Self { rupa: Rupa::Cincin, ..Self::mandala(unsur, pos, jari, umur) }
    }
    pub fn sinar(unsur: Unsur, pos: Vec3, ke: Vec3, tebal: f32, umur: f32) -> Self {
        Self { rupa: Rupa::Sinar, ke, ..Self::mandala(unsur, pos, tebal, umur) }
    }
    pub fn tidur(pos: Vec3, arah: Vec3, jari: f32) -> Self {
        Self { rupa: Rupa::Tidur, ke: arah, ..Self::mandala(Unsur::Cahaya, pos, jari, 7.0) }
    }
}

impl Dunia {
    pub fn gerak_efek(&mut self, dt: f32, keluar: &mut Keluaran) {
        // yang terlalu banyak membuang yang tertua, kecuali Sang Gerhana yang sedang tertidur
        let mut lebih = self.efek.len().saturating_sub(40);
        self.efek.retain(|e| lebih == 0 || matches!(e.rupa, Rupa::Tidur) || { lebih -= 1; false });
        for e in &mut self.efek {
            e.t += dt;
            let p = (e.t / e.umur).clamp(0.0, 1.0);
            let w = warna(e.unsur, 1.0 - p);
            keluar.gambar.push(match e.rupa {
                Rupa::Mandala => Gambar::Mandala { motif: e.unsur as u8, pos: e.pos, normal: Vec3::Y, jari: e.jari * (0.5 + 0.5 * p), putar: e.t, buka: (p * 2.5).min(1.0), warna: w },
                Rupa::Cincin => Gambar::Cincin { pos: e.pos, normal: Vec3::Y, jari: e.jari * p.sqrt(), tebal: 1.2, warna: w },
                Rupa::Tidur => Gambar::Sosok {
                    jenis: Sosok::Gerhana,
                    pos: e.pos - Vec3::Y * e.jari * 0.7 * p * p,
                    putaran: Quat::from_rotation_y(e.ke.x.atan2(e.ke.z)),
                    skala: e.jari,
                    fase: e.t,
                    luka: 0.0,
                    warna: [1.0, 0.92, 0.70, ((1.0 - p) * 3.0).min(1.0)],
                    nyala: 1.0 - 0.5 * p,
                    aksi: [3.0, (e.t / 5.0).min(0.6)],
                },
                Rupa::Sinar => {
                    let jenis = if e.unsur == Unsur::Petir { Sinar::Petir } else { Sinar::Cahaya };
                    Gambar::Sinar { jenis, dari: e.pos, ke: e.ke, tebal: e.jari * (1.0 - p * 0.6), warna: w, benih: (e.t * 30.0) as u32 }
                }
            });
        }
        self.efek.retain(|e| e.t < e.umur);
    }

    pub fn ledakan(&mut self, pos: Vec3, jari: f32, dmg: f32, unsur: Unsur, keluar: &mut Keluaran) {
        let kena: Vec<u32> = self.musuh.iter().filter(|m| m.hidup && m.pos.distance(pos) - m.jari < jari).map(|m| m.nomor).collect();
        for n in kena {
            self.lukai(n, dmg, unsur, true, keluar);
        }
        self.efek.push(Efek::cincin(unsur, pos, jari, 0.5));
        butir(keluar, Papan::Api, pos, Vec3::ZERO, jari * 0.9, 18, 0.6, 2.2, 0.0, warna(unsur, 1.0));
    }

    /// Satu-satunya jalan mengurangi nyawa musuh. `bebas` menembus zirah (jurus, reaksi, keahlian).
    pub fn lukai(&mut self, nomor: u32, jumlah: f32, unsur: Unsur, bebas: bool, keluar: &mut Keluaran) {
        let gerhana_bos = self.bos.as_ref().is_some_and(|b| b.nomor == nomor && b.id == 7);
        let Some(m) = self.musuh.iter_mut().find(|m| m.nomor == nomor && m.hidup && m.pingsan <= 0.0) else { return };
        let pengali = unsur.pengali(m.unsur());
        let mut n = jumlah * pengali;
        if !bebas && m.zirah() {
            n *= 0.25;
        }
        if m.uap > 0.0 {
            n *= 1.25;
        }
        if m.lemah {
            n *= 1.8;
        }
        if m.kuatan > 0.0 {
            n *= 0.6;
        }
        let n = n.min(m.nyawa);
        m.nyawa -= n;
        m.luka = 1.0;
        m.diserang += n;
        m.angka += n;
        m.angka_kuat = if pengali > 1.01 { 1 } else if pengali < 0.99 || (!bebas && m.zirah()) { -1 } else { 0 };
        self.catat.kerusakan += n;
        if gerhana_bos {
            butir(keluar, Papan::Cahaya, m.pos + arah_acak(&mut self.acak) * (m.jari + 14.0), Vec3::ZERO, 2.0, 1, 0.5, 2.0, 0.0, warna(unsur, 1.0));
        }
        let picu = match m.jejak {
            Some((lama, sisa)) if sisa > 0.0 && m.jeda_reaksi <= 0.0 => pasangan(lama, unsur),
            _ => None,
        };
        let (pos, mati) = (m.pos, m.nyawa <= 0.0);
        if picu.is_some() {
            m.jejak = None;
            m.jeda_reaksi = 2.5;
        } else {
            m.jejak = Some((unsur, 4.0));
        }
        if mati {
            self.mati(nomor, keluar);
        }
        if let Some(r) = picu {
            self.reaksi(r, nomor, pos, unsur, keluar);
        }
    }

    fn mati(&mut self, nomor: u32, keluar: &mut Keluaran) {
        let pasangan = self.musuh.iter().find(|m| m.nomor == nomor).map_or(0, |m| m.pasangan);
        // Kembar hanya tumbang bila dijatuhkan hampir bersamaan.
        if let Some(lain) = self.musuh.iter().find(|m| m.nomor == pasangan && m.hidup && pasangan != 0) {
            if lain.pingsan <= 0.0 {
                if let Some(m) = self.musuh.iter_mut().find(|m| m.nomor == nomor) {
                    m.pingsan = 4.0;
                }
                return;
            }
            self.habisi(pasangan, keluar);
        }
        self.habisi(nomor, keluar);
    }

    pub fn habisi(&mut self, nomor: u32, keluar: &mut Keluaran) {
        let Some(m) = self.musuh.iter_mut().find(|m| m.nomor == nomor && m.hidup) else { return };
        m.hidup = false;
        let (pos, arah, unsur, jari, jenis, xp) = (m.pos, m.arah, m.unsur(), m.jari, m.jenis, m.xp);
        if m.angka >= 0.5 {
            keluar.kejadian.push(KejadianTempur::Angka { pos, nilai: m.angka, kuat: m.angka_kuat });
        }
        butir(keluar, Papan::Kelopak, pos, Vec3::Y * 3.0, jari * 4.0, 22, 1.1, 0.9, 4.0, warna(unsur, 1.0));
        butir(keluar, Papan::Cahaya, pos, Vec3::ZERO, jari * 3.0, 10, 0.6, 1.8, 0.0, [1.0, 0.85, 0.45, 1.0]);
        self.efek.push(Efek::mandala(unsur, pos, jari * 3.0, 0.7));
        self.catat.mati += 1;
        match jenis {
            Some(jenis) => {
                keluar.kejadian.push(KejadianTempur::MusuhMati { jenis, pos, xp });
                bunyi(keluar, Bunyi::MusuhMati, Some(pos), 1.0);
                keluar.guncang = keluar.guncang.max(if jenis == JenisMusuh::PariInduk { 0.35 } else { 0.12 });
            }
            None => {
                if let Some(b) = self.bos.take() {
                    keluar.kejadian.push(KejadianTempur::BosKalah(b.id));
                    bunyi(keluar, Bunyi::BosKalah, Some(pos), 1.0);
                    keluar.guncang = 0.8;
                    for u in Unsur::SEMUA {
                        butir(keluar, Papan::Bintang, pos, arah_acak(&mut self.acak) * 25.0, 15.0, 12, 2.0, 2.4, 2.0, warna(u, 1.0));
                    }
                    self.efek.push(Efek::mandala(Unsur::Cahaya, pos, jari * 4.0, 2.0));
                    if sb_isi::bos(b.id).wujud == WujudBos::Sosok(Sosok::Gerhana) {
                        self.efek.push(Efek::tidur(pos, arah, jari));
                    }
                }
                self.peluru.clear();
            }
        }
    }

    fn reaksi(&mut self, r: Reaksi, nomor: u32, pos: Vec3, unsur: Unsur, keluar: &mut Keluaran) {
        let (k, l) = (self.kuat, self.lebar_reaksi);
        let sekitar = |d: &Self, jari: f32| -> Vec<(u32, Vec3)> {
            let mut v: Vec<_> = d.musuh.iter().filter(|m| m.hidup && m.nomor != nomor && m.pos.distance(pos) - m.jari < jari * l).map(|m| (m.nomor, m.pos)).collect();
            v.sort_by(|a, b| a.1.distance_squared(pos).total_cmp(&b.1.distance_squared(pos)));
            v
        };
        let nama = match r {
            Reaksi::Uap => {
                self.ubah(nomor, |m| m.uap = 6.0);
                butir(keluar, Papan::Asap, pos, Vec3::Y * 6.0, 8.0, 14, 1.4, 3.0, -2.0, [0.9, 0.92, 1.0, 0.7]);
                "Uap"
            }
            Reaksi::Kobaran => {
                let kena = sekitar(self, 24.0);
                self.ubah(nomor, |m| m.bakar = 3.0);
                for (n, p) in kena {
                    self.efek.push(Efek::sinar(Unsur::Api, pos, p, 1.0, 0.4));
                    self.ubah(n, |m| m.bakar = 3.0);
                    self.lukai(n, k * 1.5, Unsur::Api, true, keluar);
                }
                self.efek.push(Efek::cincin(Unsur::Api, pos, 24.0 * l, 0.6));
                "Kobaran"
            }
            Reaksi::Sengatan => {
                let mut dari = pos;
                for (n, p) in sekitar(self, 45.0).into_iter().take(5) {
                    self.efek.push(Efek::sinar(Unsur::Petir, dari, p, 1.4, 0.35));
                    dari = p;
                    self.lukai(n, k * 1.3, Unsur::Petir, true, keluar);
                }
                self.lukai(nomor, k, Unsur::Petir, true, keluar);
                "Sengatan"
            }
            Reaksi::BekuTotal => {
                self.ubah(nomor, |m| m.bekukan(3.0));
                butir(keluar, Papan::Salju, pos, Vec3::ZERO, 10.0, 20, 1.2, 1.2, 2.0, warna(Unsur::Es, 1.0));
                "Beku Total"
            }
            Reaksi::Lumpur => {
                self.ubah(nomor, |m| m.lambat = 5.0);
                butir(keluar, Papan::Percik, pos, Vec3::Y * -8.0, 6.0, 18, 1.0, 1.3, 20.0, [0.6, 0.45, 0.3, 1.0]);
                "Lumpur"
            }
            Reaksi::Badai => {
                self.ubah(nomor, |m| m.susulan = (4, 0.2));
                "Badai"
            }
            Reaksi::Magnet => {
                for (n, _) in sekitar(self, 40.0) {
                    self.ubah(n, |m| m.sedot = Some((pos, 2.0)));
                    self.lukai(n, k * 0.5, Unsur::Tanah, true, keluar);
                }
                self.efek.push(Efek::cincin(Unsur::Tanah, pos, 40.0 * l, 0.6));
                "Magnet"
            }
            Reaksi::Gerhana => {
                self.ledakan(pos, 30.0 * l, k * 4.0, Unsur::Bayangan, keluar);
                self.efek.push(Efek::mandala(Unsur::Cahaya, pos, 34.0 * l, 1.0));
                self.catat.meter += 15.0;
                keluar.guncang = keluar.guncang.max(0.45);
                "Gerhana"
            }
        };
        self.catat.reaksi += 1;
        keluar.kejadian.push(KejadianTempur::Reaksi { nama, pos });
        bunyi(keluar, Bunyi::Reaksi(unsur), Some(pos), 1.0);
        self.efek.push(Efek::mandala(unsur, pos, 12.0, 0.6));
    }

    pub fn ubah(&mut self, nomor: u32, f: impl FnOnce(&mut super::Musuh)) {
        if let Some(m) = self.musuh.iter_mut().find(|m| m.nomor == nomor) {
            f(m);
        }
    }
}
