//! Empat belas musuh kecil: tiap jenis punya gerak, tanda, dan serangannya sendiri.
use super::peluru::jarak_ruas;
use super::reaksi::Efek;
use super::{Dunia, MAKS_MUSUH, bunyi, butir, warna};
use glam::{Quat, Vec3};
use sb_kontrak::Unsur;
use sb_kontrak::bunyi::Bunyi;
use sb_kontrak::isi::JenisMusuh;
use sb_kontrak::tampil::{Gambar, Papan, Sinar, Sosok};
use sb_kontrak::tempur::*;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Keadaan {
    #[default]
    Siaga,
    Tanda,
    Serang,
    Pulih,
}

#[derive(Default)]
pub(crate) struct Musuh {
    pub nomor: u32,
    /// Kosong untuk bos.
    pub jenis: Option<JenisMusuh>,
    pub unsur: Option<Unsur>,
    pub pos: Vec3,
    pub vel: Vec3,
    pub arah: Vec3,
    pub nyawa: f32,
    pub maks: f32,
    pub serang: f32,
    pub laju: f32,
    pub jari: f32,
    pub xp: u32,
    pub level: u8,
    pub hidup: bool,
    pub keadaan: Keadaan,
    pub(super) t: f32,
    pub(super) waktu: f32,
    pub(super) jeda: f32,
    pub(super) sudut: f32,
    pub(super) sasar: Vec3,
    pub luka: f32,
    pub beku: f32,
    pub lambat: f32,
    pub uap: f32,
    pub bakar: f32,
    pub sedot: Option<(Vec3, f32)>,
    pub jejak: Option<(Unsur, f32)>,
    pub jeda_reaksi: f32,
    /// Sisa sambaran Badai dan jedanya.
    pub susulan: (u8, f32),
    pub angka: f32,
    pub(super) angka_t: f32,
    pub angka_kuat: i8,
    /// Kerusakan diterima sejak rantai terpasang.
    pub diserang: f32,
    /// Sisa dikuatkan Penyanyi.
    pub kuatan: f32,
    pub pasangan: u32,
    pub pingsan: f32,
    pub(super) induk: u32,
    /// Titik lemah bos terbuka.
    pub lemah: bool,
}

/// Lama aba-aba dan lama serangan tiap jenis, dalam detik.
fn lama(jenis: JenisMusuh) -> (f32, f32) {
    let tanda = match jenis {
        JenisMusuh::Penyelam | JenisMusuh::PariInduk => 1.1,
        JenisMusuh::Ubur | JenisMusuh::Ranjau | JenisMusuh::Penelan => 0.9,
        JenisMusuh::Topeng | JenisMusuh::Cermin => 0.65,
        _ => 0.75,
    };
    let serang = match jenis {
        JenisMusuh::Bayang | JenisMusuh::Penyelam | JenisMusuh::Kawanan => 1.2,
        JenisMusuh::Pengikat => 3.0,
        JenisMusuh::Penelan => 2.0,
        _ => 0.05,
    };
    (tanda, serang)
}

impl Musuh {
    pub fn unsur(&self) -> Unsur {
        self.unsur.unwrap_or(Unsur::Bayangan)
    }

    /// Perisai hanya terbuka dari belakang atau sesudah menghantam; Cermin terlindung saat cerminnya naik.
    pub fn zirah(&self) -> bool {
        match self.jenis {
            Some(JenisMusuh::Perisai) => self.keadaan != Keadaan::Pulih && self.lemah_belakang(),
            Some(JenisMusuh::Cermin) => self.cermin_naik(),
            _ => false,
        }
    }

    /// Benar bila penyerang (arah `sasar`) masih berada di depan perisai.
    fn lemah_belakang(&self) -> bool {
        self.arah.dot((self.sasar - self.pos).normalize_or_zero()) > 0.0
    }

    fn cermin_naik(&self) -> bool {
        self.beku <= 0.0 && self.t.rem_euclid(5.5) < 3.0
    }

    pub fn bekukan(&mut self, detik: f32) {
        if self.jenis.is_some() {
            self.beku = self.beku.max(detik);
        } else {
            self.lambat = self.lambat.max(detik);
        }
    }

    pub fn info(&self) -> InfoMusuh {
        InfoMusuh { nomor: self.nomor, jenis: self.jenis, pos: self.pos, jari: self.jari, nyawa: (self.nyawa / self.maks).clamp(0.0, 1.0), unsur: self.unsur(), zirah: self.zirah() }
    }

    /// Sembilan gagak abu berputar rapat, dengan jelaga dan bara yang tertinggal di antaranya.
    /// Rekaman gerak menyerang: ancang-ancang sampai setengahnya, lalu menghantam, lalu pulih. Hanya tampilan.
    fn aksi(&self) -> [f32; 2] {
        let Some(jenis) = self.jenis else { return [0.0; 2] };
        let (tanda, serang) = lama(jenis);
        let hantam = if serang > 0.1 { 0.7 } else { 0.55 };
        let p = |lama: f32| (self.waktu / lama).clamp(0.0, 1.0);
        match self.keadaan {
            Keadaan::Siaga => [0.0; 2],
            Keadaan::Tanda => [1.0, 0.5 * p(tanda)],
            Keadaan::Serang => [1.0, 0.5 + (hantam - 0.5) * p(serang)],
            Keadaan::Pulih => [1.0, hantam + (1.0 - hantam) * p(if jenis == JenisMusuh::Perisai { 2.2 } else { 0.8 })],
        }
    }

    fn gambar_kawanan(&self, badan: [f32; 4], bara: [f32; 4], nyala: f32, keluar: &mut Keluaran) {
        let rapat = self.jari * if self.keadaan == Keadaan::Tanda { 0.6 } else { 1.0 };
        let t = if self.beku > 0.0 { self.nomor as f32 } else { self.t };
        for i in 0..9 {
            let f = i as f32;
            let a = t * (1.5 + 0.12 * f) + f * 2.4;
            let pos = self.pos + Vec3::new(a.cos() * (0.45 + 0.07 * f), (a * 0.7 + f).sin() * 0.55, a.sin() * (0.45 + 0.07 * f)) * rapat;
            // hidung mengikuti lingkarannya, badan miring ke dalam
            let putaran = Quat::from_rotation_y(-a) * Quat::from_rotation_x((a * 0.7 + f).cos() * -0.35) * Quat::from_rotation_z(0.5);
            keluar.gambar.push(Gambar::Sosok { jenis: Sosok::Kawanan, pos, putaran, skala: 1.75, fase: t + f * 0.37, luka: self.luka, warna: badan, nyala: (nyala * 2.0).min(1.0), aksi: [0.0; 2] });
            if i % 3 == 0 {
                keluar.gambar.push(Gambar::Papan { jenis: Papan::Asap, pos: self.pos + (pos - self.pos) * 0.7, jari: 1.8 + self.luka, putar: a, warna: badan, nyala: 0.3 });
            } else if i % 3 == 1 {
                keluar.gambar.push(Gambar::Papan { jenis: Papan::Kunang, pos: self.pos - (pos - self.pos) * 0.9, jari: 0.9 + self.luka, putar: a, warna: bara, nyala: 0.6 });
            }
        }
    }

    /// Kurangi semua hitung mundur.
    pub fn menua(&mut self, dt: f32) {
        self.t += dt;
        for v in [&mut self.beku, &mut self.lambat, &mut self.uap, &mut self.bakar, &mut self.jeda_reaksi, &mut self.kuatan] {
            *v = (*v - dt).max(0.0);
        }
        self.luka = (self.luka - dt * 5.0).max(0.0);
        if let Some((_, sisa)) = &mut self.jejak {
            *sisa -= dt;
        }
    }

    /// Angka kerusakan yang terkumpul, dikirim empat kali sedetik.
    pub fn lapor_angka(&mut self, dt: f32, keluar: &mut Keluaran) {
        self.angka_t += dt;
        if self.angka_t >= 0.25 && self.angka >= 0.5 {
            keluar.kejadian.push(KejadianTempur::Angka { pos: self.pos + Vec3::Y * self.jari, nilai: self.angka, kuat: self.angka_kuat });
            self.angka = 0.0;
            self.angka_t = 0.0;
        }
    }
}

impl Dunia {
    pub fn tambah(&mut self, jenis: JenisMusuh, pos: Vec3, level: u8, unsur: Unsur) -> u32 {
        if !pos.is_finite() || self.musuh.iter().filter(|m| m.hidup && m.jenis.is_some()).count() >= MAKS_MUSUH {
            return 0;
        }
        let d = sb_isi::musuh(jenis);
        let skala = 1.0 + 0.12 * f32::from(level.max(1) - 1);
        self.nomor += 1;
        let nomor = self.nomor;
        let pasangan = if jenis == JenisMusuh::Kembar {
            self.musuh.iter_mut().find(|m| m.hidup && m.jenis == Some(jenis) && m.pasangan == 0).map(|m| {
                m.pasangan = nomor;
                m.nomor
            })
        } else {
            None
        };
        let sudut = self.acak.antara(-1.2, 1.2);
        self.musuh.push(Musuh {
            nomor,
            jenis: Some(jenis),
            unsur: Some(unsur),
            pos,
            arah: Vec3::Z,
            nyawa: d.nyawa * skala,
            maks: d.nyawa * skala,
            serang: d.serang * skala,
            laju: d.laju,
            jari: d.jari,
            xp: d.xp,
            level,
            hidup: true,
            jeda: self.acak.antara(1.0, 2.5),
            sudut,
            sasar: pos + Vec3::Z,
            pasangan: pasangan.unwrap_or(0),
            ..Musuh::default()
        });
        self.efek.push(Efek::mandala(unsur, pos, d.jari * 2.5, 0.8));
        nomor
    }

    /// Cermin memantulkan semburan menjadi serpih, dengan tanda lebih dulu.
    pub fn cermin_pantul(&mut self, nomor: u32, k: &KonteksTempur, keluar: &mut Keluaran) {
        if let Some(m) = self.musuh.iter_mut().find(|m| m.nomor == nomor && m.hidup) {
            if m.jenis == Some(JenisMusuh::Cermin) && m.cermin_naik() && m.keadaan == Keadaan::Siaga {
                m.keadaan = Keadaan::Tanda;
                m.waktu = 0.0;
                m.sasar = k.pemain;
                bunyi(keluar, Bunyi::Peringatan, Some(m.pos), 0.6);
            }
        }
    }

    pub fn gerak_musuh(&mut self, dt: f32, k: &KonteksTempur, keluar: &mut Keluaran) {
        let penyanyi: Vec<(u32, Vec3)> = self.musuh.iter().filter(|m| m.hidup && m.jenis == Some(JenisMusuh::Penyanyi) && m.beku <= 0.0).map(|m| (m.nomor, m.pos)).collect();
        let posisi: Vec<(u32, Vec3)> = self.musuh.iter().filter(|m| m.hidup).map(|m| (m.nomor, m.pos)).collect();
        let mut lahir: Vec<(Vec3, u32, u8)> = vec![];
        let mut petir: Vec<u32> = vec![];
        let mut bakar: Vec<u32> = vec![];
        let mut daftar = std::mem::take(&mut self.musuh);
        for m in &mut daftar {
            if !m.hidup {
                continue;
            }
            m.menua(dt);
            m.lapor_angka(dt, keluar);
            if m.bakar > 0.0 {
                bakar.push(m.nomor);
            }
            if m.susulan.0 > 0 {
                m.susulan.1 -= dt;
                if m.susulan.1 <= 0.0 {
                    m.susulan = (m.susulan.0 - 1, 0.4);
                    petir.push(m.nomor);
                }
            }
            let Some(jenis) = m.jenis else { continue };
            if m.pingsan > 0.0 {
                m.pingsan -= dt;
                if m.pingsan <= 0.0 {
                    m.nyawa = m.maks * 0.4;
                }
                continue;
            }
            if jenis != JenisMusuh::Penyanyi && penyanyi.iter().any(|p| p.1.distance(m.pos) < 40.0) {
                m.kuatan = 0.3;
            }
            if let Some((tuju, sisa)) = m.sedot {
                m.pos += (tuju - m.pos) * (3.0 * dt).min(1.0);
                m.sedot = (sisa > dt).then_some((tuju, sisa - dt));
            }
            let ke = k.pemain - m.pos;
            let jarak = ke.length();
            let ke_n = ke.normalize_or(Vec3::Z);
            // Perisai menoleh lambat supaya bisa disusul dari belakang.
            let putar = if jenis == JenisMusuh::Perisai { 0.55 } else { 5.0 };
            if m.beku <= 0.0 {
                m.arah = m.arah.lerp(ke_n, (putar * dt).min(1.0)).normalize_or(ke_n);
            }
            if jenis == JenisMusuh::Perisai {
                m.sasar = k.pemain;
            }
            let terlibat = jarak < 320.0;

            // Gerak: ikut laju pemain lalu mengoreksi ke tempat di depannya.
            let depan = Vec3::new(k.depan.x, 0.0, k.depan.z).normalize_or(Vec3::Z);
            let (jauh, tinggi, ikut) = match jenis {
                JenisMusuh::Bayang => (32.0, 2.0, 0.95),
                JenisMusuh::Kembar => (38.0, 4.0, 0.95),
                JenisMusuh::Pelontar => (70.0, 0.0, 0.0),
                JenisMusuh::Perisai => (30.0, 0.0, 0.35),
                JenisMusuh::Penyelam => (35.0, 45.0, 0.95),
                JenisMusuh::Kawanan => (8.0, 0.0, 0.9),
                JenisMusuh::Pengikat => (30.0, -22.0, 0.95),
                JenisMusuh::Penyanyi => (65.0, 12.0, 0.9),
                JenisMusuh::Cermin => (40.0, 3.0, 0.9),
                JenisMusuh::Penelan => (30.0, -4.0, 0.9),
                JenisMusuh::Ranjau => (0.0, 0.0, 0.0),
                JenisMusuh::Ubur => (22.0, 6.0, 0.6),
                JenisMusuh::Topeng => (42.0, 0.0, 1.0),
                JenisMusuh::PariInduk => (60.0, 18.0, 0.85),
            };
            let arah_slot = Quat::from_rotation_y(m.sudut + (m.t * 0.35).sin() * 0.35) * depan;
            let mut tuju = k.pemain + k.kecepatan * 0.25 + arah_slot * jauh + Vec3::Y * (tinggi + (m.t * 1.3 + m.sudut * 3.0).sin() * 3.0);
            if matches!(jenis, JenisMusuh::Ranjau) {
                tuju = m.pos + ke_n * 10.0;
            }
            let serbu = m.keadaan == Keadaan::Serang && matches!(jenis, JenisMusuh::Bayang | JenisMusuh::Penyelam | JenisMusuh::Kawanan);
            let mut vel = (k.kecepatan.clamp_length_max(120.0) * ikut + (tuju - m.pos).clamp_length_max(m.laju)) * f32::from(u8::from(terlibat));
            if serbu {
                vel = k.kecepatan.clamp_length_max(120.0) * 0.8 + (m.sasar - m.pos).normalize_or_zero() * 65.0;
                // Titik sasar ikut kerangka pemain agar serbuan tetap bisa dielak ke samping.
                m.sasar += k.kecepatan * 0.8 * dt;
            } else if m.keadaan == Keadaan::Tanda {
                vel = k.kecepatan.clamp_length_max(120.0) * ikut;
            }
            let rem = if m.beku > 0.0 { 0.0 } else if m.lambat > 0.0 { 0.35 } else { 1.0 };
            m.vel = m.vel.lerp(vel * rem, (if serbu { 6.0 } else { 2.2 } * dt).min(1.0));
            m.pos += m.vel * dt;
            if m.lambat > 0.0 {
                m.pos.y -= 9.0 * dt;
            }
            // Saling menjauh.
            for (n, p) in &posisi {
                if *n != m.nomor && p.distance_squared(m.pos) < 100.0 {
                    m.pos += (m.pos - *p).normalize_or(Vec3::X) * 8.0 * dt;
                }
            }
            let lantai = k.medan.lantai(m.pos.x, m.pos.z, m.pos.y).tinggi;
            m.pos.y = if jenis == JenisMusuh::Pelontar { lantai + m.jari } else { m.pos.y.max(lantai + m.jari + 1.0) };

            if m.beku > 0.0 || !terlibat {
                continue;
            }
            m.waktu += dt;
            let (lama_tanda, lama_serang) = lama(jenis);
            let jangkau = match jenis {
                JenisMusuh::Pelontar => 140.0,
                JenisMusuh::Ranjau => 24.0,
                JenisMusuh::Ubur => 45.0,
                JenisMusuh::Pengikat => 60.0,
                JenisMusuh::Kawanan => 40.0,
                _ => 110.0,
            };
            match m.keadaan {
                Keadaan::Siaga => {
                    m.jeda -= dt * if m.kuatan > 0.0 { 1.4 } else { 1.0 };
                    // Cermin juga menembak sendiri bila didiamkan.
                    if m.jeda <= 0.0 && jarak < jangkau {
                        m.keadaan = Keadaan::Tanda;
                        m.waktu = 0.0;
                        m.sasar = if jenis == JenisMusuh::Perisai { m.sasar } else { k.pemain };
                        bunyi(keluar, Bunyi::Peringatan, Some(m.pos), 0.4);
                    }
                }
                Keadaan::Tanda => {
                    let p = (m.waktu / lama_tanda).min(1.0);
                    let w = [1.0, 0.35, 0.2, 0.4 + 0.6 * p];
                    keluar.gambar.push(Gambar::Cincin { pos: m.pos, normal: ke_n, jari: m.jari * (3.0 - 2.0 * p), tebal: 0.5, warna: w });
                    match jenis {
                        JenisMusuh::Penyelam | JenisMusuh::Bayang => {
                            keluar.gambar.push(Gambar::Sinar { jenis: Sinar::Benang, dari: m.pos, ke: k.pemain, tebal: 0.3, warna: w, benih: m.nomor });
                        }
                        JenisMusuh::Ubur => keluar.gambar.push(Gambar::Cincin { pos: m.pos, normal: Vec3::Y, jari: 26.0, tebal: 0.4, warna: w }),
                        JenisMusuh::Ranjau => keluar.gambar.push(Gambar::Mandala { motif: 1, pos: m.pos, normal: ke_n, jari: 18.0, putar: m.t, buka: p, warna: w }),
                        _ => {}
                    }
                    if m.waktu >= lama_tanda {
                        m.keadaan = Keadaan::Serang;
                        m.waktu = 0.0;
                        m.diserang = 0.0;
                        m.sasar = match jenis {
                            JenisMusuh::Bayang | JenisMusuh::Penyelam | JenisMusuh::Kawanan => k.pemain + (k.pemain - m.pos).normalize_or_zero() * 14.0,
                            _ => m.sasar,
                        };
                        let (s, u) = (m.serang, m.unsur());
                        match jenis {
                            JenisMusuh::Kembar => self.bidik_pemain(m.pos, k, 55.0, 0.0, s, u, keluar),
                            JenisMusuh::Pelontar => {
                                const G: f32 = 22.0;
                                let lama = (jarak / 60.0).clamp(0.7, 1.8);
                                for i in -1..=1 {
                                    let sasar = k.pemain + Vec3::new(i as f32 * 9.0, 0.0, 0.0);
                                    let vel = (sasar - m.pos) / lama + Vec3::Y * (0.5 * G * lama) + k.kecepatan * 0.85;
                                    self.tembakkan(m.pos, vel, G, 0.0, s, 2.0, u);
                                }
                                bunyi(keluar, Bunyi::PeluruMusuh, Some(m.pos), 0.9);
                            }
                            JenisMusuh::Perisai => self.bidik_pemain(m.pos + m.arah * m.jari, k, 40.0, 0.0, s, u, keluar),
                            JenisMusuh::Penyanyi => {
                                self.efek.push(Efek::cincin(u, m.pos, 40.0, 0.8));
                                for i in -1..=1 {
                                    self.bidik_pemain(m.pos, k, 45.0, i as f32 * 0.22, s, u, keluar);
                                }
                            }
                            JenisMusuh::Cermin => self.bidik_pemain(m.pos, k, 70.0, 0.0, s, Unsur::Cahaya, keluar),
                            JenisMusuh::Ranjau => {
                                self.efek.push(Efek::cincin(u, m.pos, 18.0, 0.5));
                                butir(keluar, Papan::Salju, m.pos, Vec3::ZERO, 22.0, 24, 0.8, 1.4, 2.0, warna(u, 1.0));
                                if jarak < 19.0 {
                                    self.sakiti(s, k.kebal);
                                }
                                m.hidup = false;
                                keluar.kejadian.push(KejadianTempur::MusuhMati { jenis, pos: m.pos, xp: 0 });
                                bunyi(keluar, Bunyi::MusuhMati, Some(m.pos), 1.0);
                            }
                            JenisMusuh::Ubur => {
                                self.efek.push(Efek::cincin(Unsur::Petir, m.pos, 26.0, 0.35));
                                for i in 0..4 {
                                    let ujung = m.pos + Quat::from_rotation_y(i as f32 * 1.57 + m.t) * Vec3::X * 26.0;
                                    self.efek.push(Efek::sinar(Unsur::Petir, m.pos, ujung, 0.8, 0.3));
                                }
                                if jarak < 27.0 {
                                    self.sakiti(s, k.kebal);
                                } else {
                                    let arah = ke_n * 26.0 + k.kecepatan * 0.85;
                                    self.tembakkan(m.pos, arah, 0.0, 0.8, s * 0.7, 2.0, u);
                                }
                            }
                            JenisMusuh::Topeng => {
                                for i in -1..=1 {
                                    self.bidik_pemain(m.pos, k, 65.0, i as f32 * 0.14, s, u, keluar);
                                }
                            }
                            JenisMusuh::PariInduk => {
                                let anak = posisi.len() + lahir.len();
                                if anak < MAKS_MUSUH && m.induk < 4 {
                                    m.induk += 1;
                                    lahir.push((m.pos - Vec3::Y * m.jari, m.nomor, m.level));
                                }
                                for i in -2..=2 {
                                    self.bidik_pemain(m.pos, k, 42.0, i as f32 * 0.2, s, u, keluar);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                Keadaan::Serang => {
                    match jenis {
                        JenisMusuh::Bayang | JenisMusuh::Penyelam | JenisMusuh::Kawanan => {
                            if ke.length() < m.jari + 4.5 {
                                self.sakiti(m.serang, k.kebal);
                                m.waktu = lama_serang;
                            }
                        }
                        JenisMusuh::Pengikat => {
                            // Rantai putus bila dijauhi, dielak, atau pengikatnya cukup dihajar.
                            if jarak > 75.0 || k.kebal || m.diserang > m.maks * 0.3 {
                                self.catat.hindar |= k.kebal;
                                m.waktu = lama_serang;
                            } else {
                                keluar.gambar.push(Gambar::Sinar { jenis: Sinar::Benang, dari: m.pos, ke: k.pemain, tebal: 1.1, warna: warna(m.unsur(), 1.0), benih: (m.t * 12.0) as u32 });
                                if m.waktu % 0.8 < dt {
                                    self.sakiti(m.serang * 0.6, false);
                                }
                            }
                        }
                        JenisMusuh::Penelan => {
                            let ujung = m.pos + m.arah * 42.0;
                            keluar.gambar.push(Gambar::Corong { pos: m.pos - Vec3::Y * 4.0, jari: 9.0, tinggi: 9.0, putar: m.t * 7.0, warna: warna(m.unsur(), 0.5) });
                            keluar.gambar.push(Gambar::Sinar { jenis: Sinar::Benang, dari: ujung, ke: m.pos, tebal: 3.0, warna: warna(m.unsur(), 0.5), benih: (m.t * 20.0) as u32 });
                            if jarak_ruas(m.pos - k.pemain, ujung - k.pemain) < 8.0 && m.waktu % 0.6 < dt {
                                self.sakiti(m.serang * 0.7, k.kebal);
                                self.catat.meter -= 4.0;
                                m.nyawa = (m.nyawa + m.maks * 0.03).min(m.maks);
                            }
                        }
                        _ => {}
                    }
                    if m.waktu >= lama_serang {
                        m.keadaan = Keadaan::Pulih;
                        m.waktu = 0.0;
                    }
                }
                Keadaan::Pulih => {
                    if m.waktu >= if jenis == JenisMusuh::Perisai { 2.2 } else { 0.8 } {
                        m.keadaan = Keadaan::Siaga;
                        m.jeda = self.acak.antara(1.6, 3.2) + if jenis == JenisMusuh::PariInduk { 2.0 } else { 0.0 };
                    }
                }
            }
        }
        daftar.append(&mut self.musuh);
        self.musuh = daftar;

        for (pos, induk, level) in lahir {
            let unsur = self.cari(induk).map_or(Unsur::Bayangan, super::Musuh::unsur);
            self.tambah(JenisMusuh::Bayang, pos, level, unsur);
            bunyi(keluar, Bunyi::Telur, Some(pos), 0.8);
        }
        for n in bakar {
            let dmg = self.kuat * 0.35 * dt;
            // Api lanjutan tidak meninggalkan jejak unsur baru.
            let jejak = self.cari(n).and_then(|m| m.jejak);
            self.lukai(n, dmg, Unsur::Api, true, keluar);
            self.ubah(n, |m| m.jejak = jejak);
        }
        for n in petir {
            if let Some(p) = self.cari(n).map(|m| m.pos) {
                self.efek.push(Efek::sinar(Unsur::Petir, p + Vec3::Y * 45.0, p, 1.8, 0.25));
                let dmg = self.kuat * 0.6;
                self.lukai(n, dmg, Unsur::Petir, true, keluar);
            }
        }
    }

    pub fn gambar_musuh(&self, k: &KonteksTempur, keluar: &mut Keluaran) {
        for m in &self.musuh {
            let Some(jenis) = m.jenis else { continue };
            let u = m.unsur();
            let [r, g, b, _] = warna(u, 1.0);
            // Gelap bernyala, bukan hitam polos.
            let badan = [0.16 + r * 0.3, 0.13 + g * 0.3, 0.3 + b * 0.3, 1.0];
            let pingsan = m.pingsan > 0.0;
            // yang bersayap menukik atau mendongak ke sasarannya; yang lain tetap tegak
            let sayap = matches!(jenis, JenisMusuh::Bayang | JenisMusuh::Kembar | JenisMusuh::Penyelam | JenisMusuh::Topeng | JenisMusuh::PariInduk);
            let tunduk = if sayap { (-m.arah.y).clamp(-1.0, 1.0).asin().clamp(-0.6, 0.6) } else { 0.0 };
            let putaran = Quat::from_rotation_y(m.arah.x.atan2(m.arah.z)) * Quat::from_rotation_x(tunduk);
            let nyala = if pingsan { 0.05 } else { 0.35 + m.luka * 0.4 };
            if jenis == JenisMusuh::Kawanan {
                m.gambar_kawanan(badan, warna(u, 1.0), nyala, keluar);
            } else {
                keluar.gambar.push(Gambar::Sosok { jenis: jenis.sosok(), pos: m.pos, putaran, skala: m.jari, fase: if m.beku > 0.0 { m.nomor as f32 * 0.7 } else { m.t + m.nomor as f32 * 0.7 }, luka: m.luka, warna: badan, nyala, aksi: m.aksi() });
            }
            if !pingsan {
                keluar.gambar.push(Gambar::Papan { jenis: Papan::Cahaya, pos: m.pos, jari: m.jari * 1.5, putar: 0.0, warna: warna(u, 0.28), nyala: 0.6 });
            }
            if m.beku > 0.0 {
                keluar.gambar.push(Gambar::Bola { jenis: sb_kontrak::tampil::Bola::Es, pos: m.pos, jari: m.jari * 1.3, warna: warna(Unsur::Es, 0.5), nyala: 0.3 });
            }
            if m.zirah() {
                keluar.gambar.push(Gambar::Mandala { motif: u as u8, pos: m.pos + m.arah * m.jari * 1.1, normal: m.arah, jari: m.jari * 1.1, putar: 0.0, buka: 1.0, warna: warna(u, 0.7) });
            }
            if m.kuatan > 0.0 {
                keluar.gambar.push(Gambar::Cincin { pos: m.pos, normal: Vec3::Y, jari: m.jari * 1.6, tebal: 0.25, warna: [1.0, 0.8, 0.4, 0.7] });
            }
            if m.pasangan > m.nomor {
                if let Some(l) = self.cari(m.pasangan).filter(|l| l.pos.distance(k.pemain) < 200.0) {
                    keluar.gambar.push(Gambar::Sinar { jenis: Sinar::Benang, dari: m.pos, ke: l.pos, tebal: 0.35, warna: warna(u, 0.6), benih: m.nomor });
                }
            }
        }
    }
}
