//! Senjata pemain (semburan, keahlian, tembakan) dan peluru musuh.
use super::reaksi::Efek;
use super::{Dunia, MAKS_PELURU, Tempur, arah_acak, bunyi, butir, warna};
use glam::{Quat, Vec3};
use sb_kontrak::Unsur;
use sb_kontrak::bunyi::Bunyi;
use sb_kontrak::isi::{EfekPusaka, JenisKeahlian};
use sb_kontrak::tampil::{Benda, Bola, Gambar, Papan, Sinar};
use sb_kontrak::tempur::*;

const JANGKAU: f32 = 90.0;

/// Peluru musuh.
pub(crate) struct Peluru {
    pos: Vec3,
    vel: Vec3,
    berat: f32,
    /// Kuat membelok mengejar, radian per detik.
    kejar: f32,
    serang: f32,
    jari: f32,
    unsur: Unsur,
    umur: f32,
    dihindar: bool,
}

/// Tembakan pemain dari keahlian atau pusaka.
pub(crate) struct Tembak {
    pos: Vec3,
    vel: Vec3,
    sasar: u32,
    dmg: f32,
    ledak: f32,
    unsur: Unsur,
    umur: f32,
}

/// Titik terdekat ruas a-b terhadap titik asal.
pub(crate) fn jarak_ruas(a: Vec3, b: Vec3) -> f32 {
    let d = b - a;
    let t = (-a.dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (a + d * t).length()
}

impl Dunia {
    #[allow(clippy::too_many_arguments)]
    pub fn tembakkan(&mut self, pos: Vec3, vel: Vec3, berat: f32, kejar: f32, serang: f32, jari: f32, unsur: Unsur) {
        if self.peluru.len() < MAKS_PELURU {
            self.peluru.push(Peluru { pos, vel, berat, kejar, serang, jari, unsur, umur: 4.5, dihindar: false });
        }
    }

    /// Peluru ikut kerangka gerak pemain supaya laju terbang tidak membuatnya mustahil dielak.
    #[allow(clippy::too_many_arguments)]
    pub fn bidik_pemain(&mut self, dari: Vec3, k: &KonteksTempur, laju: f32, sudut: f32, serang: f32, unsur: Unsur, keluar: &mut Keluaran) {
        let arah = Quat::from_rotation_y(sudut) * (k.pemain - dari).normalize_or(Vec3::Z);
        self.tembakkan(dari, arah * laju + k.kecepatan * 0.85, 0.0, 0.0, serang, 1.3, unsur);
        bunyi(keluar, Bunyi::PeluruMusuh, Some(dari), 0.6);
    }

    fn lontarkan(&mut self, pos: Vec3, vel: Vec3, sasar: u32, dmg: f32, ledak: f32, unsur: Unsur) {
        if self.tembak.len() < 32 {
            self.tembak.push(Tembak { pos, vel, sasar, dmg, ledak, unsur, umur: 2.5 });
        }
    }

    pub fn gerak_peluru(&mut self, dt: f32, k: &KonteksTempur, keluar: &mut Keluaran) {
        let mut daftar = std::mem::take(&mut self.peluru);
        daftar.retain_mut(|p| {
            let lama = p.pos - (k.pemain - k.kecepatan * dt);
            p.umur -= dt;
            p.vel.y -= p.berat * dt;
            if p.kejar > 0.0 {
                let ke = (k.pemain - p.pos).normalize_or_zero();
                let laju = p.vel.length();
                p.vel = p.vel.normalize_or_zero().lerp(ke, (p.kejar * dt).min(1.0)).normalize_or(ke) * laju;
            }
            p.pos += p.vel * dt;
            let jarak = jarak_ruas(lama, p.pos - k.pemain);
            if k.kebal && jarak < 6.0 && !p.dihindar {
                p.dihindar = true;
                self.catat.hindar = true;
            }
            if !k.kebal && jarak < 3.5 + p.jari {
                self.sakiti(p.serang, false);
                butir(keluar, Papan::Percik, p.pos, k.kecepatan, 10.0, 8, 0.4, 0.8, 0.0, warna(p.unsur, 1.0));
                return false;
            }
            // pecahan arang berputar di dalam bola nyalanya
            let putaran = Quat::from_rotation_arc(Vec3::Z, p.vel.normalize_or(Vec3::Z)) * Quat::from_rotation_z(p.umur * 9.0);
            let [r, g, b, _] = warna(p.unsur, 1.0);
            keluar.gambar.push(Gambar::Benda { jenis: Benda::Peluru, pos: p.pos, putaran, skala: Vec3::splat(p.jari * 1.35), warna: [0.45 + r * 0.55, 0.45 + g * 0.55, 0.45 + b * 0.55, 1.0], nyala: 1.0 });
            keluar.gambar.push(Gambar::Bola { jenis: Bola::Peluru, pos: p.pos, jari: p.jari, warna: warna(p.unsur, 1.0), nyala: 0.9 });
            keluar.gambar.push(Gambar::Papan { jenis: Papan::Cahaya, pos: p.pos, jari: p.jari * 2.4, putar: p.umur, warna: warna(p.unsur, 0.3), nyala: 0.7 });
            p.umur > 0.0 && p.pos.y > k.medan.lantai(p.pos.x, p.pos.z, p.pos.y).tinggi
        });
        self.peluru = daftar;

        let daftar = std::mem::take(&mut self.tembak);
        for mut t in daftar {
            t.umur -= dt;
            if let Some(m) = self.cari(t.sasar) {
                let laju = t.vel.length();
                let ke = (m.pos - t.pos).normalize_or_zero();
                t.vel = t.vel.normalize_or_zero().lerp(ke, (8.0 * dt).min(1.0)).normalize_or(ke) * laju;
            }
            let lama = t.pos;
            t.pos += t.vel * dt;
            let kena = self.musuh.iter().find(|m| m.hidup && m.pingsan <= 0.0 && jarak_ruas(lama - m.pos, t.pos - m.pos) < m.jari + 2.0).map(|m| m.nomor);
            if let Some(n) = kena {
                if t.ledak > 0.0 {
                    self.ledakan(t.pos, t.ledak, t.dmg, t.unsur, keluar);
                } else {
                    self.lukai(n, t.dmg, t.unsur, true, keluar);
                }
            } else if t.umur > 0.0 {
                let jari = if t.ledak > 0.0 { 3.0 } else { 1.2 };
                keluar.gambar.push(Gambar::Papan { jenis: Papan::Cahaya, pos: t.pos, jari: jari * 2.0, putar: t.umur * 8.0, warna: warna(t.unsur, 0.9), nyala: 1.0 });
                keluar.gambar.push(Gambar::Sinar { jenis: Sinar::Cahaya, dari: t.pos - t.vel * 0.05, ke: t.pos, tebal: jari, warna: warna(t.unsur, 0.6), benih: 0 });
                self.tembak.push(t);
            } else if t.ledak > 0.0 {
                self.ledakan(t.pos, t.ledak, t.dmg, t.unsur, keluar);
            }
        }
    }
}

impl Tempur {
    pub(super) fn senjata(&mut self, dt: f32, k: &KonteksTempur, keluar: &mut Keluaran) {
        let Some((unsur, serang, keahlian, siap)) = self.anggota().map(|a| (a.p.unsur, a.p.serang.max(0.0), a.p.keahlian, a.jeda <= 0.0)) else { return };
        let mulut = k.pemain + k.depan.normalize_or(Vec3::Z) * 7.0;
        let mut arah = k.bidik.normalize_or(k.depan.normalize_or(Vec3::Z));
        let utama = self.sasaran.and_then(|n| self.dunia.cari(n)).and_then(|m| {
            let d = m.pos - mulut;
            (d.length() - m.jari < JANGKAU && arah.angle_between(d.normalize_or(arah)) < 0.6).then_some((m.nomor, m.pos))
        });
        if let Some((_, p)) = utama {
            arah = (p - mulut).normalize_or(arah);
        }

        if k.masukan.keahlian && !self.tahan_keahlian && siap {
            if let Some(a) = self.anggota_mut() {
                a.jeda = keahlian.jeda;
            }
            self.keahlian(keahlian.jenis, keahlian.kuat.max(0.1), serang, unsur, mulut, arah, k, keluar);
        }

        if self.punya(EfekPusaka::KepakMembakar) && k.kecepatan.length() > 20.0 {
            let dekat: Vec<u32> = self.dunia.musuh.iter().filter(|m| m.hidup && m.bakar <= 0.0 && m.pos.distance(k.pemain) - m.jari < 22.0).map(|m| m.nomor).collect();
            for n in dekat {
                self.dunia.ubah(n, |m| m.bakar = 2.0);
            }
        }

        if !k.masukan.sembur {
            self.detak_sembur = 0.0;
            return;
        }
        let mut dps = serang;
        if self.punya(EfekPusaka::LajuTempur) && k.kecepatan.length() > 50.0 {
            dps *= 1.2;
        }
        let jauh = utama.map_or(JANGKAU, |(_, p)| mulut.distance(p));
        let mut kena: Vec<(u32, f32)> = self
            .dunia
            .musuh
            .iter()
            .filter(|m| m.hidup && m.pingsan <= 0.0)
            .filter_map(|m| {
                let d = m.pos - mulut;
                let maju = d.dot(arah);
                let samping = (d - arah * maju).length();
                let porsi = if utama.is_some_and(|u| u.0 == m.nomor) { 1.0 } else { 0.6 };
                (maju > -m.jari && maju - m.jari < JANGKAU && samping < m.jari + 2.0 + maju.max(0.0) * 0.14).then_some((m.nomor, porsi))
            })
            .collect();
        if self.punya(EfekPusaka::SemburBercabang) {
            let lain = self
                .dunia
                .musuh
                .iter()
                .filter(|m| m.hidup && m.pingsan <= 0.0 && m.pos.distance(mulut) < JANGKAU && !kena.iter().any(|x| x.0 == m.nomor))
                .min_by(|a, b| a.pos.distance_squared(mulut).total_cmp(&b.pos.distance_squared(mulut)))
                .map(|m| (m.nomor, m.pos));
            if let Some((n, p)) = lain {
                kena.push((n, 0.5));
                keluar.gambar.push(Gambar::Sinar { jenis: Sinar::Benang, dari: mulut, ke: p, tebal: 0.8, warna: warna(unsur, 0.8), benih: (self.waktu * 20.0) as u32 });
            }
        }
        let bekukan = k.kecepatan.y < -20.0 && self.punya(EfekPusaka::TukikMembekukan);
        for (n, porsi) in kena {
            if bekukan {
                self.dunia.ubah(n, |m| {
                    if m.jeda_reaksi <= 0.0 {
                        m.bekukan(1.0);
                    }
                });
            }
            self.dunia.cermin_pantul(n, k, keluar);
            self.dunia.lukai(n, dps * porsi * dt, unsur, false, keluar);
        }

        self.detak_pencari -= dt;
        if self.detak_pencari <= 0.0 && self.punya(EfekPusaka::PeluruPencari) {
            if let Some((n, _)) = utama {
                self.detak_pencari = 1.2;
                self.dunia.lontarkan(mulut, arah * 120.0 + Vec3::Y * 30.0, n, serang * 0.5, 0.0, unsur);
            }
        }
        self.detak_sembur -= dt;
        if self.detak_sembur <= 0.0 {
            self.detak_sembur = 0.12;
            bunyi(keluar, Bunyi::Sembur(unsur), None, 0.8);
            if utama.is_some() {
                bunyi(keluar, Bunyi::Kena(unsur), utama.map(|u| u.1), 0.5);
            }
        }
        self.rupa_sembur(unsur, mulut, arah, jauh, k, keluar);
    }

    /// Delapan rupa semburan; total butir baru per bingkai jauh di bawah 25.
    fn rupa_sembur(&mut self, u: Unsur, dari: Vec3, arah: Vec3, jauh: f32, k: &KonteksTempur, keluar: &mut Keluaran) {
        let (t, w) = (self.waktu, warna(u, 0.9));
        let ke = dari + arah * jauh;
        let ikut = arah * 120.0 + k.kecepatan;
        let benih = (t * 24.0) as u32;
        let samping = arah.cross(Vec3::Y).normalize_or(Vec3::X);
        let atas = samping.cross(arah);
        let sinar = |keluar: &mut Keluaran, jenis, a, b, tebal, warna, benih| keluar.gambar.push(Gambar::Sinar { jenis, dari: a, ke: b, tebal, warna, benih });
        let fase = |i: u32| (t * 2.2 + i as f32 / 5.0).fract();
        match u {
            Unsur::Api => {
                butir(keluar, Papan::Api, dari, ikut, 14.0, 12, jauh / 130.0, 2.6, -1.0, w);
                butir(keluar, Papan::Percik, dari, ikut, 22.0, 5, 0.5, 0.7, 5.0, [1.0, 0.8, 0.35, 1.0]);
                for i in 0..5 {
                    let f = fase(i);
                    keluar.gambar.push(Gambar::Papan { jenis: Papan::Api, pos: dari + arah * (f * jauh), jari: 1.5 + f * 6.0, putar: t * 3.0 + i as f32, warna: warna(u, 0.8 * (1.0 - f * 0.6)), nyala: 0.9 });
                }
            }
            Unsur::Es => {
                sinar(keluar, Sinar::Cahaya, dari, ke, 1.0, w, benih);
                butir(keluar, Papan::Salju, dari, ikut, 18.0, 10, jauh / 130.0, 1.1, 0.0, w);
                for i in 0..4 {
                    let pos = dari + arah * (fase(i) * jauh);
                    keluar.gambar.push(Gambar::Benda { jenis: Benda::Kristal, pos, putaran: Quat::from_rotation_arc(Vec3::Y, arah), skala: Vec3::new(1.2, 3.0, 1.2), warna: w, nyala: 0.8 });
                }
            }
            Unsur::Angin => {
                for i in 0..5 {
                    let f = fase(i);
                    keluar.gambar.push(Gambar::Cincin { pos: dari + arah * (f * jauh), normal: arah, jari: 1.0 + f * 8.0, tebal: 0.6, warna: warna(u, 1.0 - f) });
                }
                butir(keluar, Papan::Kelopak, dari, ikut, 20.0, 9, jauh / 130.0, 0.9, 0.0, w);
            }
            Unsur::Tanah => {
                for i in 0..6 {
                    let f = fase(i);
                    let geser = (samping * (i as f32 * 2.4).sin() + atas * (i as f32 * 2.4).cos()) * (f * 4.0);
                    let skala = Vec3::splat(0.8 + 0.3 * (i % 3) as f32);
                    keluar.gambar.push(Gambar::Benda { jenis: Benda::Batu, pos: dari + arah * (f * jauh) + geser, putaran: Quat::from_rotation_x(t * 9.0 + i as f32), skala, warna: w, nyala: 0.35 });
                }
                butir(keluar, Papan::Percik, dari, ikut, 16.0, 10, jauh / 130.0, 1.2, 8.0, w);
            }
            Unsur::Petir => {
                sinar(keluar, Sinar::Petir, dari, ke, 1.3, w, benih);
                sinar(keluar, Sinar::Petir, dari, ke + samping * 5.0, 0.5, warna(u, 0.6), benih + 7);
                sinar(keluar, Sinar::Petir, dari, ke - samping * 5.0, 0.5, warna(u, 0.6), benih + 13);
                butir(keluar, Papan::Percik, ke, k.kecepatan, 18.0, 8, 0.3, 0.8, 0.0, w);
            }
            Unsur::Air => {
                sinar(keluar, Sinar::Cahaya, dari, ke, 2.2, warna(u, 0.55), benih);
                for i in 0..5 {
                    let pos = dari + arah * (fase(i) * jauh) + atas * (t * 14.0 + i as f32 * 1.7).sin() * 1.6;
                    keluar.gambar.push(Gambar::Bola { jenis: Bola::Air, pos, jari: 1.4, warna: w, nyala: 0.5 });
                }
                butir(keluar, Papan::Cahaya, ke, k.kecepatan, 14.0, 10, 0.5, 0.9, 14.0, w);
            }
            Unsur::Cahaya => {
                sinar(keluar, Sinar::Cahaya, dari, ke, 2.6, warna(u, 0.75), benih);
                sinar(keluar, Sinar::Cahaya, dari, ke, 0.9, [1.0, 1.0, 0.95, 1.0], benih);
                keluar.gambar.push(Gambar::Mandala { motif: u as u8, pos: dari + arah * 3.0, normal: arah, jari: 4.0, putar: t * 3.0, buka: 1.0, warna: w });
                butir(keluar, Papan::Bintang, ke, k.kecepatan, 12.0, 8, 0.5, 1.2, 0.0, w);
            }
            Unsur::Bayangan => {
                for i in 0..3 {
                    let a = t * 6.0 + i as f32 * 2.1;
                    sinar(keluar, Sinar::Benang, dari, ke + (samping * a.cos() + atas * a.sin()) * 4.0, 1.0, w, benih + i);
                }
                butir(keluar, Papan::Asap, dari, ikut, 10.0, 7, jauh / 130.0, 2.2, -2.0, warna(u, 0.7));
                butir(keluar, Papan::Kunang, ke, k.kecepatan, 10.0, 6, 0.6, 0.8, 0.0, w);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn keahlian(&mut self, jenis: JenisKeahlian, kuat: f32, serang: f32, u: Unsur, mulut: Vec3, arah: Vec3, k: &KonteksTempur, keluar: &mut Keluaran) {
        bunyi(keluar, Bunyi::Keahlian(u), None, 1.0);
        keluar.guncang = keluar.guncang.max(0.3);
        self.dunia.efek.push(Efek::mandala(u, k.pemain, 16.0, 0.7));
        let dmg = serang * kuat;
        let sekitar = |d: &Dunia, pusat: Vec3, jari: f32| -> Vec<(u32, Vec3)> {
            d.musuh.iter().filter(|m| m.hidup && m.pos.distance(pusat) - m.jari < jari).map(|m| (m.nomor, m.pos)).collect()
        };
        let titik = self.sasaran.and_then(|n| self.dunia.cari(n)).map_or(mulut + arah * 50.0, |m| m.pos);
        match jenis {
            JenisKeahlian::PeluruPencari => {
                let sasar = sekitar(&self.dunia, mulut, 130.0);
                for i in 0..8 {
                    let n = sasar.get(i % sasar.len().max(1)).map_or(0, |s| s.0);
                    let laju = (arah + arah_acak(&mut self.dunia.acak) * 0.8).normalize_or(arah) * 110.0 + k.kecepatan;
                    self.dunia.lontarkan(mulut, laju, n, dmg * 0.6, 0.0, u);
                }
            }
            JenisKeahlian::Ledakan => {
                let n = self.sasaran.unwrap_or(0);
                self.dunia.lontarkan(mulut, arah * 100.0 + k.kecepatan, n, dmg * 3.0, 24.0, u);
            }
            JenisKeahlian::Perisai => self.perisai = self.perisai.max((4.0 * kuat).min(7.0)),
            JenisKeahlian::Sembuh => {
                let aktif = self.aktif as usize;
                for (i, a) in self.regu.iter_mut().enumerate() {
                    if let Some(a) = a.as_mut().filter(|a| a.nyawa > 0.0) {
                        a.nyawa = (a.nyawa + kuat * if i == aktif { 0.35 } else { 0.15 }).min(1.0);
                    }
                }
                butir(keluar, Papan::Kelopak, k.pemain, k.kecepatan, 14.0, 24, 1.2, 1.0, -3.0, [0.7, 1.0, 0.65, 1.0]);
            }
            JenisKeahlian::Terjang => {
                self.perisai = self.perisai.max(1.2);
                for (n, p) in sekitar(&self.dunia, k.pemain + arah * 28.0, 30.0) {
                    self.dunia.efek.push(Efek::sinar(u, k.pemain, p, 1.6, 0.3));
                    self.dunia.lukai(n, dmg * 2.5, u, true, keluar);
                }
                self.dunia.efek.push(Efek::sinar(u, k.pemain, k.pemain + arah * 55.0, 4.0, 0.4));
            }
            JenisKeahlian::Hisap => {
                for (n, _) in sekitar(&self.dunia, titik, 60.0) {
                    self.dunia.ubah(n, |m| m.sedot = Some((titik, 2.0)));
                    self.dunia.lukai(n, dmg, u, true, keluar);
                }
                self.dunia.efek.push(Efek::cincin(u, titik, 40.0, 1.0));
                self.dunia.efek.push(Efek::mandala(u, titik, 20.0, 2.0));
            }
            JenisKeahlian::Rantai => {
                let mut v = sekitar(&self.dunia, mulut, 100.0);
                v.sort_by(|a, b| a.1.distance_squared(mulut).total_cmp(&b.1.distance_squared(mulut)));
                let mut dari = mulut;
                for (n, p) in v.into_iter().take(6) {
                    self.dunia.efek.push(Efek::sinar(u, dari, p, 1.6, 0.45));
                    dari = p;
                    self.dunia.lukai(n, dmg * 1.6, u, true, keluar);
                }
            }
            JenisKeahlian::Beku => {
                for (n, _) in sekitar(&self.dunia, k.pemain, 70.0) {
                    self.dunia.ubah(n, |m| m.bekukan(2.5));
                    self.dunia.lukai(n, dmg, u, true, keluar);
                }
                self.dunia.efek.push(Efek::cincin(Unsur::Es, k.pemain, 70.0, 0.7));
                butir(keluar, Papan::Salju, k.pemain, k.kecepatan, 45.0, 24, 1.0, 1.4, 1.0, warna(Unsur::Es, 1.0));
            }
        }
    }
}
