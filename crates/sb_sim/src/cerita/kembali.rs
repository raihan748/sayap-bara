//! Alasan untuk kembali: sapaan, harian, telur, jelajah kandang, Menara Seribu Sayap, Gerhana.
use super::*;
use sb_kontrak::Acak;
use sb_kontrak::simpan::{Harian, Jelajah, Telur};
use sb_kontrak::ui::HasilUi;

#[derive(Default)]
pub(super) struct Sesi {
    pub pos_lalu: Option<Vec3>,
    disapa: bool,
    lama: f32,
    ikatan: f32,
    meter: f32,
    istirahat: bool,
    pub menara: Option<Menara>,
    /// Berkah menara: serang, nyawa.
    pub berkah: [u8; 2],
}

pub(super) struct Menara {
    lantai: u32,
    sejak: f32,
    muncul: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Tugas {
    Kalahkan,
    Terbang,
    Tujuan,
    Makan,
    Misi,
    Lentera,
}

const TUGAS: [(Tugas, u16, &str); 6] = [
    (Tugas::Kalahkan, 15, "Kalahkan 15 bayangan"),
    (Tugas::Terbang, 8000, "Terbang sejauh 8 km"),
    (Tugas::Tujuan, 4, "Selesaikan 4 tujuan misi"),
    (Tugas::Makan, 1, "Suapi seekor naga"),
    (Tugas::Misi, 1, "Tamatkan satu misi"),
    (Tugas::Lentera, 6, "Kumpulkan 6 lentera misi"),
];

/// Tiga tugas hari itu; sama untuk semua pemain.
fn pilih(hari: u32) -> [(Tugas, u16, &'static str); 3] {
    let mut a = Acak::baru(hari);
    let mut sisa = TUGAS.to_vec();
    std::array::from_fn(|_| {
        let i = ((a.f() * sisa.len() as f32) as usize).min(sisa.len().saturating_sub(1));
        sisa.swap_remove(i)
    })
}

/// Kalimat dan sasaran tiga tugas harian, untuk layar Harian.
pub fn tugas_harian(hari: u32) -> [(&'static str, u16); 3] {
    pilih(hari).map(|(_, n, t)| (t, n))
}

impl Cerita {
    pub(super) fn catat_harian(&mut self, t: Tugas, n: u16) {
        let h = &mut self.simpan.harian;
        for (m, (jenis, target, _)) in h.maju.iter_mut().zip(pilih(h.hari)) {
            if jenis == t {
                *m = m.saturating_add(n).min(target);
            }
        }
    }

    /// Jam yang mundur sedikit (zona waktu) diabaikan; mundur jauh dianggap jam yang baru dibetulkan.
    fn hari_baru(&mut self, hari: u32, keluar: &mut Vec<PerintahCerita>) {
        let ganti = |lama: u32| hari > lama || hari.saturating_add(2) < lama;
        if ganti(self.simpan.harian.hari) {
            self.simpan.harian = Harian { hari, ..Default::default() };
        }
        let lalu = self.simpan.hari_terakhir;
        if ganti(lalu) {
            self.simpan.hari_terakhir = hari;
            // Absen tidak memadamkan apa pun.
            if hari > lalu {
                self.simpan.lentera = self.simpan.lentera.saturating_add(1);
                warta(keluar, format!("Lentera ke-{} menyala di Pohon Lentera.", self.simpan.lentera));
                keluar.push(PerintahCerita::Simpan);
            }
        }
    }

    pub(super) fn sambut(&mut self, k: &KonteksCerita, keluar: &mut Vec<PerintahCerita>) {
        if !std::mem::replace(&mut self.sesi.disapa, true) {
            let id = self.simpan.formasi.into_iter().flatten().next().unwrap_or(0);
            let nama = sb_isi::naga(id).nama;
            let sapa = match self.simpan.punya(id).map_or(1, |n| n.ikatan) {
                0..=3 => format!("{nama} mengangkat kepalanya dan mengendus tanganmu."),
                4..=7 => format!("{nama} berputar riang menyambutmu."),
                _ => format!("{nama} sudah menunggu di ambang kandang. Ia menempelkan dahinya ke dahimu."),
            };
            warta(keluar, sapa);
            let pulang = self.simpan.jelajah.iter().filter(|j| k.detik_dinding - j.mulai >= j.jam as f64 * 3600.0).count();
            if pulang > 0 {
                warta(keluar, format!("{pulang} naga sudah pulang menjelajah. Lihat Kandang."));
            }
        }
        self.hari_baru(k.hari, keluar);
    }

    /// Hal yang berjalan selama pemain terbang: telur, ikatan, waktu main.
    pub(super) fn waktu_berjalan(&mut self, dt: f32, k: &KonteksCerita, lalu: Vec3, keluar: &mut Vec<PerintahCerita>) {
        if k.hari != self.simpan.harian.hari {
            self.hari_baru(k.hari, keluar);
        }
        self.simpan.waktu_main += dt as f64;
        self.sesi.lama += dt;
        if self.sesi.lama > 5400.0 && !std::mem::replace(&mut self.sesi.istirahat, true) {
            warta(keluar, "Nagamu menguap. Istirahat sebentar juga enak, lho.");
        }
        self.sesi.ikatan += dt;
        if self.sesi.ikatan >= 60.0 {
            self.sesi.ikatan = 0.0;
            for id in self.simpan.formasi.into_iter().flatten() {
                self.beri_ikatan(id, 8 + 2 * self.simpan.bangunan[4] as u32);
            }
            keluar.push(PerintahCerita::Simpan);
        }
        let d = k.pos.distance(lalu);
        // Perpindahan seketika bukan jarak terbang.
        if !d.is_finite() || d > 200.0 * dt {
            return;
        }
        self.sesi.meter += d;
        if self.sesi.meter >= 1.0 {
            self.catat_harian(Tugas::Terbang, self.sesi.meter as u16);
            self.sesi.meter = self.sesi.meter.fract();
        }
        for t in &mut self.simpan.telur {
            t.sisa -= d;
        }
        while let Some(i) = self.simpan.telur.iter().position(|t| t.sisa <= 0.0) {
            let t = self.simpan.telur.remove(i);
            if self.beri_naga(t.naga) {
                if let Some(n) = self.simpan.naga.iter_mut().find(|n| n.id == t.naga) {
                    n.corak = t.corak;
                }
                warta(keluar, format!("Telur menetas: {} ikut denganmu!", sb_isi::naga(t.naga).nama));
            } else {
                let s = self.beri_sisik(150);
                warta(keluar, format!("Telur menetas. Anaknya terbang pulang dan meninggalkan {s} Sisik."));
            }
            keluar.extend([PerintahCerita::SegarkanFormasi, PerintahCerita::Simpan]);
        }
    }

    /// Salah bila sarang telur penuh.
    pub(super) fn beri_telur(&mut self, benih: u32) -> bool {
        if self.simpan.telur.len() >= 3 {
            return false;
        }
        let mut a = Acak::baru(benih);
        let calon: Vec<u8> = (0..sb_isi::NAGA.len() as u8)
            .filter(|&i| self.simpan.punya(i).is_none() && !self.simpan.telur.iter().any(|t| t.naga == i))
            .filter(|&i| !matches!(sb_isi::naga(i).dapat, sb_kontrak::isi::CaraDapat::Misi(_)))
            .collect();
        let naga = calon.get((a.f() * calon.len() as f32) as usize).copied().unwrap_or(0);
        self.simpan.telur.push(Telur { naga, corak: (a.f() * 4.0) as u8 % 4, sisa: a.antara(4000.0, 8000.0) });
        true
    }

    pub(super) fn ambil_harian(&mut self, n: u8, keluar: &mut Vec<PerintahCerita>) {
        let h = &mut self.simpan.harian;
        let tugas = pilih(h.hari);
        let n = n as usize;
        let selesai = tugas.get(n).is_some_and(|t| h.maju.get(n).is_some_and(|&m| m >= t.1));
        match h.diambil.get_mut(n) {
            Some(d) if selesai && !*d => *d = true,
            _ => return warta(keluar, "Tugas itu belum bisa diambil."),
        }
        let s = self.beri_sisik(120 + 18 * self.simpan.bangunan[5] as u32);
        self.beri_xp(60, keluar);
        warta(keluar, format!("Hadiah harian: {s} Sisik."));
        keluar.push(PerintahCerita::Simpan);
    }

    pub(super) fn kirim_jelajah(&mut self, id: u8, jam: u8, k: &KonteksCerita, keluar: &mut Vec<PerintahCerita>) {
        let s = &self.simpan;
        let boleh = (2..=12).contains(&jam)
            && s.punya(id).is_some()
            && !s.formasi.contains(&Some(id))
            && !s.jelajah.iter().any(|j| j.naga == id)
            && k.detik_dinding.is_finite();
        if !boleh || s.jelajah.len() >= s.bangunan[0] as usize {
            return warta(keluar, "Belum bisa berangkat. Perlu tempat di Kandang dan naga cadangan.");
        }
        self.simpan.jelajah.push(Jelajah { naga: id, mulai: k.detik_dinding, jam });
        warta(keluar, format!("{} berangkat menjelajah {jam} jam.", sb_isi::naga(id).nama));
        keluar.push(PerintahCerita::Simpan);
    }

    pub(super) fn ambil_jelajah(&mut self, id: u8, k: &KonteksCerita, keluar: &mut Vec<PerintahCerita>) {
        let Some(i) = self.simpan.jelajah.iter().position(|j| j.naga == id) else { return warta(keluar, "Ia tidak sedang pergi.") };
        let Some(j) = self.simpan.jelajah.get_mut(i) else { return };
        let lewat = k.detik_dinding - j.mulai;
        // Jam perangkat mundur jauh: hitung ulang dari sekarang supaya ia tidak tertahan selamanya.
        if lewat < -3600.0 {
            j.mulai = k.detik_dinding;
        }
        let sisa = j.jam as f64 * 3600.0 - lewat.max(0.0);
        if !lewat.is_finite() || sisa > 0.0 {
            let menit = if sisa.is_finite() { (sisa / 60.0).ceil() as u32 } else { 0 };
            return warta(keluar, format!("Belum pulang, sekitar {menit} menit lagi."));
        }
        let jam = self.simpan.jelajah.remove(i).jam as u32;
        let s = self.beri_sisik(jam * (30 + 5 * self.simpan.bangunan[5] as u32));
        let mut baris = vec![("Sisik".into(), format!("+{s}"))];
        self.beri_xp(jam * 20, keluar);
        if jam >= 6 {
            let u = sb_isi::naga(id).unsur;
            self.beri_inti(u, 1);
            baris.push(("Inti".into(), format!("{u:?}")));
        }
        let kartu = (0..sb_isi::KARTU.len().min(255) as u8).find(|c| !self.simpan.kartu.contains(c));
        let mut kalimat = "Ia pulang dengan mata berbinar.".to_string();
        if let Some(c) = kartu {
            self.simpan.kartu.push(c);
            if let Some((judul, isi)) = sb_isi::KARTU.get(c as usize) {
                kalimat = format!("{judul}. {isi}");
            }
        }
        if jam >= 8 && self.beri_telur(k.hari.wrapping_add(id as u32)) {
            baris.push(("Telur".into(), "1".into()));
        }
        let judul = format!("{} pulang", sb_isi::naga(id).nama);
        keluar.extend([PerintahCerita::Hasil(HasilUi { judul, kalimat, baris, naga_baru: None, gagal: false }), PerintahCerita::Simpan]);
    }

    pub(super) fn mulai_menara(&mut self, keluar: &mut Vec<PerintahCerita>) {
        self.sesi.menara = Some(Menara { lantai: 1, sejak: 0.0, muncul: false });
        self.sesi.berkah = [0; 2];
        self.sisi.lepas();
        if let Some(j) = &mut self.jalan {
            j.ulang_tujuan();
        }
        warta(keluar, "Menara Seribu Sayap. Setinggi apa kamu bisa naik?");
        keluar.extend([PerintahCerita::BersihkanMusuh, PerintahCerita::SegarkanFormasi]);
    }

    pub(super) fn akhiri_menara(&mut self, keluar: &mut Vec<PerintahCerita>) {
        let Some(m) = self.sesi.menara.take() else { return };
        self.sesi.berkah = [0; 2];
        let baris = vec![("Lantai".into(), m.lantai.to_string()), ("Tertinggi".into(), self.simpan.menara_tertinggi.to_string())];
        let hasil = HasilUi { judul: "Menara Seribu Sayap".into(), kalimat: "Pendakian yang hebat.".into(), baris, naga_baru: None, gagal: true };
        keluar.extend([PerintahCerita::Hasil(hasil), PerintahCerita::SegarkanFormasi, PerintahCerita::Simpan]);
    }

    pub(super) fn langkah_menara(&mut self, dt: f32, k: &KonteksCerita, keluar: &mut Vec<PerintahCerita>) {
        let pulau = self.simpan.pulau;
        let level = |l: u32| (MASUK.get(pulau as usize).copied().unwrap_or(1) as u32 + l).min(99) as u8;
        let Some(m) = &mut self.sesi.menara else { return };
        let lantai = m.lantai;
        let bos = (lantai % 10 == 0).then(|| ((lantai / 10 - 1) % sb_isi::BOS.len().max(1) as u32) as u8);
        m.sejak += dt;
        self.info = InfoTujuan { teks: format!("Menara Seribu Sayap: lantai {lantai}"), ..Default::default() };
        if !m.muncul {
            if m.sejak < 2.0 {
                return;
            }
            (m.muncul, m.sejak) = (true, 0.0);
            match bos {
                Some(bos) => keluar.push(PerintahCerita::MunculkanBos { bos, pos: k.pos + Vec3::new(0.0, 30.0, 150.0), level: level(lantai) }),
                None => {
                    let jenis = sb_isi::pulau(pulau).musuh;
                    let n = (3 + lantai / 2).min(12);
                    munculkan(k, (0..n).filter_map(|i| jenis.get((i + lantai) as usize % jenis.len().max(1)).copied()), level(lantai), keluar);
                }
            }
            return;
        }
        let tuntas = match bos {
            Some(b) => k.kejadian.contains(&KejadianTempur::BosKalah(b)),
            None => k.musuh_hidup == 0 && m.sejak > 1.5,
        };
        if tuntas {
            *m = Menara { lantai: lantai.saturating_add(1), sejak: 0.0, muncul: false };
            self.simpan.menara_tertinggi = self.simpan.menara_tertinggi.max(lantai);
            self.beri_sisik(10 + lantai.min(40));
            if lantai % 3 == 0 {
                let i = (lantai / 3 % 2) as usize;
                if let Some(b) = self.sesi.berkah.get_mut(i) {
                    *b = b.saturating_add(1);
                }
                warta(keluar, if i == 0 { "Berkah: semburanmu lebih panas." } else { "Berkah: sisikmu lebih tebal." });
                keluar.push(PerintahCerita::SegarkanFormasi);
            }
            keluar.push(PerintahCerita::Simpan);
        }
    }

    pub(super) fn mulai_gerhana(&mut self, keluar: &mut Vec<PerintahCerita>) {
        let selesai = (0..self.daftar.len().min(255)).all(|i| self.simpan.misi_selesai.contains(&(i as u8)));
        if !self.simpan.tamat || !selesai || self.simpan.gerhana >= 5 {
            return warta(keluar, "Gerhana berikutnya terbuka setelah cerita ditamatkan.");
        }
        self.simpan.gerhana += 1;
        self.simpan.misi_selesai.clear();
        self.simpan.pulau = 0;
        (self.jalan, self.ajak, self.sesi.menara, self.jeda) = (None, None, None, 3.0);
        warta(keluar, format!("Gerhana {} turun. Musuh lebih kuat, hadiah lebih besar.", self.simpan.gerhana));
        keluar.extend([PerintahCerita::BersihkanMusuh, PerintahCerita::PindahPulau(0), PerintahCerita::Simpan]);
    }
}
