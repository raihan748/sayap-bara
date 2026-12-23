//! Delapan bos, tiga babak. Tiap serangan bertanda lebih dulu; titik lemah terbuka saat jeda.
use super::musuh::Musuh;
use super::peluru::jarak_ruas;
use super::reaksi::Efek;
use super::{Dunia, bunyi, butir, warna};
use glam::{Quat, Vec3};
use sb_kontrak::isi::{JenisMusuh, SeranganBos, WujudBos};
use sb_kontrak::tampil::{Bola, Gambar, NagaTampil, Papan, Sinar};
use sb_kontrak::tempur::*;
use sb_kontrak::{Bunyi, KeadaanNaga, PoseNaga, Unsur};

const ARENA: f32 = 220.0;
const TANDA: f32 = 1.1;

pub(crate) struct Bos {
    pub id: u8,
    pub nomor: u32,
    pub babak: u8,
    level: u8,
    arena: Vec3,
    urut: usize,
    /// Waktu dalam keadaan sekarang: jeda, atau serangan yang dimulai dari tandanya.
    t: f32,
    serangan: Option<SeranganBos>,
    sasar: Vec3,
    arah: Vec3,
    titik: [Vec3; 3],
    ketukan: u32,
    baru: bool,
    /// Rekaman gerak yang sedang dimainkan dan porsinya.
    aksi: [f32; 2],
}

impl Bos {
    /// Ancang-ancang selesai tepat saat tandanya habis, lalu sisanya mengikuti lama serangan.
    fn beraksi(&mut self, dt: f32) {
        match self.serangan {
            Some(s) => {
                let (nomor, puncak) = if matches!(s, SeranganBos::Nyanyian | SeranganBos::Hisap | SeranganBos::Panggil) { (2.0, 0.36) } else { (1.0, 0.50) };
                let porsi = if self.t < TANDA { puncak * self.t / TANDA } else { puncak + (1.0 - puncak) * (self.t - TANDA) / lama(s).max(1.1) };
                self.aksi = [nomor, porsi.clamp(0.0, 1.0)];
            }
            None if self.aksi[0] > 0.0 => {
                self.aksi[1] += dt / 2.4;
                if self.aksi[1] >= 1.0 {
                    self.aksi = [0.0; 2];
                }
            }
            None => {}
        }
    }
}

fn lama(s: SeranganBos) -> f32 {
    match s {
        SeranganBos::HujanPeluru => 1.4,
        SeranganBos::Cincin => 2.4,
        SeranganBos::SinarSapu => 2.5,
        SeranganBos::Terjang => 1.3,
        SeranganBos::Panggil => 0.2,
        SeranganBos::Sulur => 0.8,
        SeranganBos::Hisap => 3.0,
        SeranganBos::Nyanyian => 3.4,
    }
}

impl Dunia {
    pub fn tambah_bos(&mut self, id: u8, pos: Vec3, level: u8) {
        if !pos.is_finite() {
            return;
        }
        let d = sb_isi::bos(id);
        let skala = 1.0 + 0.12 * f32::from(level.max(1) - 1);
        if let Some(b) = &self.bos {
            let n = b.nomor;
            self.musuh.retain(|m| m.nomor != n);
        }
        self.nomor += 1;
        self.musuh.push(Musuh { nomor: self.nomor, unsur: Some(d.unsur), pos, arah: Vec3::Z, nyawa: d.nyawa * skala, maks: d.nyawa * skala, serang: d.serang * skala, jari: d.jari, hidup: true, ..Musuh::default() });
        self.bos = Some(Bos { id, nomor: self.nomor, babak: 0, level, arena: pos, urut: 0, t: -1.5, serangan: None, sasar: pos, arah: Vec3::Z, titik: [pos; 3], ketukan: 0, baru: true, aksi: [2.0, 0.0] });
    }

    pub fn gerak_bos(&mut self, dt: f32, k: &KonteksTempur, keluar: &mut Keluaran) {
        let Some(mut b) = self.bos.take() else { return };
        let Some(i) = self.musuh.iter().position(|m| m.nomor == b.nomor && m.hidup) else { return };
        let mut m = self.musuh.swap_remove(i);
        let d = sb_isi::bos(b.id);
        if b.baru {
            b.baru = false;
            keluar.kejadian.push(KejadianTempur::BosBabak { bos: b.id, babak: 0 });
            bunyi(keluar, Bunyi::BosMuncul, Some(m.pos), 1.0);
            self.efek.push(Efek::mandala(d.unsur, m.pos, d.jari * 3.0, 1.5));
        }
        let porsi = (m.nyawa / m.maks).clamp(0.0, 1.0);
        let babak = if porsi > 0.66 { 0 } else if porsi > 0.33 { 1 } else { 2 };
        if babak > b.babak {
            b.babak = babak;
            b.serangan = None;
            b.t = -1.0;
            b.urut = 0;
            b.aksi = [2.0, 0.0];
            self.peluru.clear();
            keluar.kejadian.push(KejadianTempur::BosBabak { bos: b.id, babak });
            bunyi(keluar, Bunyi::Gong, Some(m.pos), 1.0);
            self.efek.push(Efek::cincin(d.unsur, m.pos, 80.0, 1.2));
            keluar.guncang = keluar.guncang.max(0.5);
        }
        let data = d.babak.get(b.babak as usize).unwrap_or(&d.babak[0]);

        let ke = k.pemain - m.pos;
        let ke_n = ke.normalize_or(Vec3::Z);
        let menerjang = d.terbang && b.serangan == Some(SeranganBos::Terjang) && b.t > TANDA;
        let tuju = if menerjang {
            b.sasar
        } else if d.terbang {
            let samping = Vec3::new(ke_n.z, 0.0, -ke_n.x);
            let t = k.pemain - ke_n * (d.jari + 45.0) + samping * (k.waktu * 0.4).sin() * 25.0;
            let geser = Vec3::new(t.x - b.arena.x, 0.0, t.z - b.arena.z).clamp_length_max(ARENA);
            Vec3::new(b.arena.x + geser.x, t.y.clamp(b.arena.y - 50.0, b.arena.y + 90.0), b.arena.z + geser.z)
        } else {
            b.arena
        };
        let laju = if menerjang { 85.0 } else if m.lambat > 0.0 { 9.0 } else { 26.0 };
        let diam = b.serangan.is_some() && !menerjang;
        let vel = (tuju - m.pos).clamp_length_max(if diam { 6.0 } else { laju });
        m.vel = m.vel.lerp(vel, (3.0 * dt).min(1.0));
        m.pos += m.vel * dt;
        let lantai = k.medan.lantai(m.pos.x, m.pos.z, m.pos.y).tinggi;
        m.pos.y = if d.terbang { m.pos.y.max(lantai + m.jari) } else { lantai + m.jari * 0.8 };
        m.arah = m.arah.lerp(ke_n, (2.0 * dt).min(1.0)).normalize_or(ke_n);
        m.lemah = b.serangan.is_none() && b.t > 0.0;

        b.t += dt;
        b.beraksi(dt);
        let u = d.unsur;
        let s = m.serang;
        match b.serangan {
            None => {
                if m.lemah {
                    let pos = m.pos + m.arah * m.jari;
                    keluar.gambar.push(Gambar::Bola { jenis: Bola::Surya, pos, jari: 2.5 + (k.waktu * 6.0).sin() * 0.4, warna: [1.0, 0.85, 0.4, 0.9], nyala: 1.0 });
                }
                if b.t >= data.jeda.max(1.0) && ke.length() < ARENA * 1.5 {
                    if let Some(&sr) = data.serangan.get(b.urut % data.serangan.len().max(1)) {
                        b.urut += 1;
                        b.serangan = Some(sr);
                        b.t = 0.0;
                        b.ketukan = 0;
                        b.sasar = k.pemain;
                        b.arah = ke_n;
                        b.titik = [k.pemain, k.pemain + k.kecepatan * 0.9, k.pemain + k.kecepatan * 0.45 + Vec3::new(ke_n.z, 0.0, -ke_n.x) * 20.0];
                        bunyi(keluar, Bunyi::Peringatan, Some(m.pos), 1.0);
                    }
                }
            }
            Some(sr) if b.t < TANDA => {
                let p = b.t / TANDA;
                let w = [1.0, 0.35, 0.2, 0.35 + 0.65 * p];
                let tanda = &mut keluar.gambar;
                match sr {
                    SeranganBos::HujanPeluru | SeranganBos::Panggil => {
                        tanda.push(Gambar::Mandala { motif: u as u8, pos: m.pos + m.arah * (m.jari + 2.0), normal: m.arah, jari: m.jari, putar: b.t * 3.0, buka: p, warna: w });
                    }
                    SeranganBos::Cincin | SeranganBos::Nyanyian => {
                        b.titik[0] = k.pemain;
                        let tengah = Vec3::new(m.pos.x, k.pemain.y, m.pos.z);
                        tanda.push(Gambar::Cincin { pos: tengah, normal: Vec3::Y, jari: m.jari + 8.0 * (b.t * 18.0).sin().abs(), tebal: 1.0, warna: w });
                    }
                    SeranganBos::SinarSapu => {
                        let awal = Quat::from_rotation_y(-0.9) * b.arah;
                        tanda.push(Gambar::Sinar { jenis: Sinar::Benang, dari: m.pos, ke: m.pos + awal * 140.0, tebal: 0.6, warna: w, benih: 0 });
                        tanda.push(Gambar::Sinar { jenis: Sinar::Benang, dari: m.pos, ke: m.pos + b.arah * 140.0, tebal: 0.3, warna: w, benih: 1 });
                    }
                    SeranganBos::Terjang => {
                        tanda.push(Gambar::Sinar { jenis: Sinar::Cahaya, dari: m.pos, ke: b.sasar, tebal: 1.0 + 4.0 * p, warna: [w[0], w[1], w[2], 0.35], benih: 0 });
                    }
                    SeranganBos::Sulur => {
                        for t in b.titik {
                            tanda.push(Gambar::Mandala { motif: u as u8, pos: t, normal: Vec3::Y, jari: 9.0, putar: b.t * 2.0, buka: p, warna: w });
                        }
                    }
                    SeranganBos::Hisap => tanda.push(Gambar::Cincin { pos: m.pos, normal: ke_n, jari: 60.0 - (60.0 - m.jari) * p, tebal: 1.0, warna: w }),
                }
            }
            Some(sr) => {
                let at = b.t - TANDA;
                match sr {
                    SeranganBos::HujanPeluru => {
                        if at >= b.ketukan as f32 * 0.45 && b.ketukan < 3 {
                            let geser = (b.ketukan % 2) as f32 * 0.07;
                            for j in -4..=4 {
                                self.bidik_pemain(m.pos + m.arah * m.jari, k, 48.0, j as f32 * 0.14 + geser, s, u, keluar);
                            }
                            b.ketukan += 1;
                        }
                    }
                    // Cincin mendatar setinggi pemain saat ditandai: naik atau turun untuk lolos.
                    SeranganBos::Cincin | SeranganBos::Nyanyian => {
                        let jumlah = if sr == SeranganBos::Cincin { 1 } else { 4 };
                        let h = (k.pemain - m.pos) * Vec3::new(1.0, 0.0, 1.0);
                        for n in 0..jumlah {
                            let umur = at - n as f32 * 0.6;
                            let r = m.jari + umur * 60.0;
                            if umur < 0.0 || r > 160.0 {
                                continue;
                            }
                            let y = b.titik[0].y + if n % 2 == 1 { 12.0 } else { 0.0 };
                            keluar.gambar.push(Gambar::Cincin { pos: Vec3::new(m.pos.x, y, m.pos.z), normal: Vec3::Y, jari: r, tebal: 2.2, warna: warna(u, 0.95) });
                            if (h.length() - r).abs() < 4.0 && (k.pemain.y - y).abs() < 7.0 {
                                self.sakiti(s, k.kebal);
                            }
                        }
                        if sr == SeranganBos::Nyanyian && at >= b.ketukan as f32 * 0.6 && b.ketukan < 4 {
                            bunyi(keluar, Bunyi::Gong, Some(m.pos), 0.7);
                            b.ketukan += 1;
                        }
                    }
                    SeranganBos::SinarSapu => {
                        let arah = Quat::from_rotation_y(-0.9 + 1.8 * at / lama(sr)) * b.arah;
                        let ujung = m.pos + arah * 140.0;
                        keluar.gambar.push(Gambar::Sinar { jenis: Sinar::Cahaya, dari: m.pos, ke: ujung, tebal: 4.0, warna: warna(u, 0.9), benih: (at * 30.0) as u32 });
                        butir(keluar, Papan::Percik, ujung, Vec3::ZERO, 10.0, 3, 0.4, 1.4, 0.0, warna(u, 1.0));
                        if jarak_ruas(m.pos - k.pemain, ujung - k.pemain) < 6.0 {
                            self.sakiti(s * 1.2, k.kebal);
                        }
                    }
                    SeranganBos::Terjang => {
                        if d.terbang {
                            if ke.length() < m.jari + 5.0 {
                                self.sakiti(s * 1.3, k.kebal);
                            }
                        } else {
                            keluar.gambar.push(Gambar::Sinar { jenis: Sinar::Petir, dari: m.pos, ke: b.sasar, tebal: 5.0, warna: warna(u, 0.95), benih: (at * 20.0) as u32 });
                            if at < 0.5 && jarak_ruas(m.pos - k.pemain, b.sasar - k.pemain) < 6.0 {
                                self.sakiti(s * 1.3, k.kebal);
                            }
                        }
                    }
                    SeranganBos::Panggil => {
                        if b.ketukan == 0 {
                            b.ketukan = 1;
                            let jenis = if b.babak == 2 { JenisMusuh::Kembar } else { JenisMusuh::Bayang };
                            let ada = self.musuh.len();
                            for j in 0..2usize.min(6usize.saturating_sub(ada)) {
                                let pos = m.pos + Quat::from_rotation_y(j as f32 * 3.1 + 1.5) * m.arah * (m.jari + 8.0);
                                self.tambah(jenis, pos, b.level, u);
                            }
                        }
                    }
                    SeranganBos::Sulur => {
                        for t in b.titik {
                            let dasar = Vec3::new(t.x, k.medan.lantai(t.x, t.z, t.y).tinggi, t.z);
                            keluar.gambar.push(Gambar::Sinar { jenis: Sinar::Petir, dari: dasar, ke: t + Vec3::Y * 35.0, tebal: 6.0, warna: warna(u, 0.9), benih: (at * 15.0) as u32 });
                            let h = (k.pemain - t) * Vec3::new(1.0, 0.0, 1.0);
                            if h.length() < 9.0 && k.pemain.y < t.y + 35.0 {
                                self.sakiti(s * 1.2, k.kebal);
                            }
                        }
                    }
                    // Kontrak tidak bisa menarik pemain: yang bertahan di dalam pusaran terluka.
                    SeranganBos::Hisap => {
                        keluar.gambar.push(Gambar::Corong { pos: m.pos - Vec3::Y * 20.0, jari: 40.0, tinggi: 40.0, putar: at * 6.0, warna: warna(u, 0.4) });
                        keluar.gambar.push(Gambar::Cincin { pos: m.pos, normal: ke_n, jari: 55.0 - (at * 40.0) % 40.0, tebal: 0.8, warna: warna(u, 0.8) });
                        if ke.length() < 55.0 && at % 0.7 < dt {
                            self.sakiti(s * 0.6, k.kebal);
                            self.catat.meter -= 3.0;
                        }
                    }
                }
                if at >= lama(sr) {
                    b.serangan = None;
                    b.t = 0.0;
                }
            }
        }

        m.menua_bos();
        gambar_bos(&b, &m, k, keluar);
        self.musuh.push(m);
        self.bos = Some(b);
    }
}

impl Musuh {
    /// Bos tidak bisa dibekukan atau disedot.
    fn menua_bos(&mut self) {
        self.beku = 0.0;
        self.sedot = None;
    }
}

fn gambar_bos(b: &Bos, m: &Musuh, k: &KonteksTempur, keluar: &mut Keluaran) {
    let d = sb_isi::bos(b.id);
    let porsi = (m.nyawa / m.maks).clamp(0.0, 1.0);
    let putaran = Quat::from_rotation_y(m.arah.x.atan2(m.arah.z));
    let [r, g, bb, _] = warna(d.unsur, 1.0);
    let badan = [0.2 + r * 0.3, 0.16 + g * 0.3, 0.32 + bb * 0.3, 1.0];
    match d.wujud {
        WujudBos::Sosok(jenis) => {
            keluar.gambar.push(Gambar::Sosok { jenis, pos: m.pos, putaran, skala: m.jari, fase: k.waktu, luka: m.luka, warna: badan, nyala: 0.55 + m.luka * 0.3, aksi: b.aksi });
            keluar.gambar.push(Gambar::Mandala { motif: d.unsur as u8, pos: m.pos - m.arah * m.jari * 0.6, normal: m.arah, jari: m.jari * 1.5, putar: k.waktu * 0.3, buka: 1.0, warna: warna(d.unsur, 0.3) });
        }
        WujudBos::Naga(id) => {
            let pose = PoseNaga { kepak: 0.7, laju: m.vel.length(), rahang: f32::from(u8::from(b.serangan.is_some())), ..PoseNaga::default() };
            let keadaan = KeadaanNaga { pos: m.pos, putaran, kecepatan: m.vel, pose, daya: 1.0 - porsi };
            keluar.naga.push(NagaTampil { id, keadaan, skala: (d.jari / 6.0).clamp(1.5, 4.5), tahap: 2, corak: 0, hantu: 0.0, gelap: 1.0 });
            keluar.gambar.push(Gambar::Papan { jenis: Papan::Cahaya, pos: m.pos, jari: m.jari * 1.3, putar: 0.0, warna: warna(d.unsur, 0.2 + m.luka * 0.3), nyala: 0.6 });
        }
        WujudBos::Bola => {
            // Sang Gerhana dikenyangkan cahaya: makin terang seiring "nyawanya" turun.
            let t = 1.0 - porsi;
            let w = [0.14 + 0.86 * t, 0.08 + 0.8 * t, 0.3 + 0.35 * t, 1.0];
            keluar.gambar.push(Gambar::Bola { jenis: Bola::Gerhana, pos: m.pos, jari: m.jari, warna: w, nyala: 0.25 + 0.75 * t + m.luka * 0.15 });
            keluar.gambar.push(Gambar::Papan { jenis: Papan::Cahaya, pos: m.pos, jari: m.jari * (1.4 + t), putar: k.waktu * 0.2, warna: [1.0, 0.8, 0.45, 0.15 + 0.5 * t], nyala: t });
            for i in 0..8 {
                let a = k.waktu * 0.5 + i as f32 * 0.785;
                let arah = Quat::from_rotation_y(a) * Vec3::new(1.0, (a * 2.0).sin() * 0.4, 0.0).normalize_or(Vec3::X);
                keluar.gambar.push(Gambar::Sinar { jenis: Sinar::Benang, dari: m.pos + arah * m.jari, ke: m.pos + arah * m.jari * (1.3 + t), tebal: 0.7, warna: warna(Unsur::Cahaya, 0.3 + 0.6 * t), benih: i });
            }
        }
    }
}
