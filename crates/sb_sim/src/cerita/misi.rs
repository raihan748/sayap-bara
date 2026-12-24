//! Mesin misi: satu tujuan demi satu tujuan, tidak pernah buntu.
use sb_isi::aturan::Tugas;
use super::*;
use sb_kontrak::isi::{Hadiah, Tujuan};
use sb_kontrak::tampil::{Benda, Sosok};
use sb_kontrak::ui::HasilUi;

#[derive(Default)]
pub(super) struct Jalan {
    pub id: u8,
    /// Nomor tujuan.
    ke: usize,
    siap: bool,
    disapa: bool,
    /// Posisi pemain saat tujuan dimulai; tempat bangkit dan mengulang.
    mulai: Vec3,
    sasaran: Vec3,
    jari: f32,
    /// Lentera atau gerbang, dilewati berurutan.
    titik: Vec<Vec3>,
    i: usize,
    antre: Vec<JenisMusuh>,
    total: u16,
    pub mati: u16,
    /// Detik sejak gelombang terakhir.
    sejak: f32,
    /// Waktu tersisa untuk tujuan berbatas waktu.
    sisa: f32,
    /// Detik bertahan, mengejar, atau menunggu.
    maju: f32,
    /// Lentera kawalan atau Penunggang Topeng.
    gerak: Vec3,
    /// Laju Penunggang Topeng yang dihaluskan (m/s) dan miring badannya saat berbelok; hanya untuk tampilan.
    laju: Vec3,
    miring: f32,
    tiba: bool,
    /// Berapa kali waktunya habis: tiap kali waktunya dilonggarkan dan gerbangnya dilebarkan.
    ulang: u8,
}

impl Jalan {
    pub fn ulang_tujuan(&mut self) {
        *self = Self { id: self.id, ke: self.ke, disapa: self.disapa, ..Default::default() };
    }
}

impl Cerita {
    fn berikutnya(&self) -> Option<usize> {
        (0..self.daftar.len().min(255)).find(|i| !self.simpan.misi_selesai.contains(&(*i as u8)))
    }

    /// Lompat ke satu tujuan misi tanpa mengerjakan yang sebelumnya, hanya untuk uji.
    pub fn uji_tujuan(&mut self, misi: u8, ke: usize) {
        if self.daftar.get(misi as usize).is_some_and(|m| ke < m.tujuan.len()) {
            self.jalan = Some(Jalan { id: misi, ke, disapa: true, ..Default::default() });
        }
    }

    pub(super) fn mulai_misi(&mut self, n: u8, keluar: &mut Vec<PerintahCerita>) {
        let boleh = self.simpan.misi_selesai.contains(&n) || self.berikutnya() == Some(n as usize);
        let Some(m) = self.daftar.get(n as usize).filter(|m| boleh && m.pulau <= self.simpan.pulau_terbuka) else {
            return warta(keluar, "Misi itu belum terbuka.");
        };
        if m.pulau != self.simpan.pulau {
            self.pergi_pulau(m.pulau, keluar);
        }
        // Yang sedang berjalan ditutup baik-baik: pendakian, perebutan menara, dan keberangkatan otomatis.
        self.akhiri_menara(keluar);
        self.sisi.lepas();
        self.ajak = None;
        self.jalan = Some(Jalan { id: n, ..Default::default() });
        keluar.push(PerintahCerita::BersihkanMusuh);
    }

    /// Menghapus semua musuh sekaligus melepas menara yang sedang direbut, supaya tidak terhitung menang.
    fn kosongkan(&mut self, keluar: &mut Vec<PerintahCerita>) {
        self.sisi.lepas_rebut();
        keluar.push(PerintahCerita::BersihkanMusuh);
    }

    /// Pertarungan misi dimulai: penjaga menara yang masih mengejar tidak ikut campur.
    fn kosongkan_penjaga(&mut self, keluar: &mut Vec<PerintahCerita>) {
        if self.sisi.lepas_rebut() {
            keluar.push(PerintahCerita::BersihkanMusuh);
        }
    }

    fn batas_waktu(&self, detik: f32) -> f32 {
        let santai = if self.simpan.setelan.kesulitan == 0 { 1.3 } else { 1.0 };
        detik * santai * (1.0 + 0.07 * self.simpan.bangunan[3] as f32)
    }

    fn siapkan(&self, j: &mut Jalan, t: Tujuan, k: &KonteksCerita) {
        let di = |w: (JenisTitik, u8)| tempat(k, w.0, w.1);
        (j.siap, j.mulai, j.jari) = (true, k.pos, 45.0);
        let antre = |musuh: &[(JenisMusuh, u8)]| musuh.iter().flat_map(|&(m, n)| std::iter::repeat_n(m, n as usize)).collect::<Vec<_>>();
        match t {
            Tujuan::Ke { di: w, .. } => {
                let (p, r) = di(w);
                (j.sasaran, j.jari) = (p, r.max(45.0));
            }
            Tujuan::Kalahkan { di: w, musuh, .. } => (j.sasaran, j.antre) = (di(w).0, antre(musuh)),
            Tujuan::Kumpul { di: w, jumlah, detik, .. } => {
                j.sasaran = di(w).0;
                j.titik = (0..jumlah).map(|i| keliling(k, j.sasaran, i as f32 * 2.4, 35.0 + (i % 6) as f32 * 18.0, 28.0 + (i % 3) as f32 * 9.0)).collect();
                j.sisa = self.batas_waktu(detik);
            }
            Tujuan::Gerbang { nomor, detik, .. } => {
                j.titik = k.medan.gerbang(nomor).to_vec();
                if j.titik.is_empty() {
                    j.titik = (1..=8).map(|i| keliling(k, k.pos, i as f32 * 0.785 + nomor as f32, 220.0, 45.0)).collect();
                }
                j.sasaran = j.titik.first().copied().unwrap_or(k.pos);
                j.sisa = self.batas_waktu(detik.max(5.0));
            }
            Tujuan::Kawal { dari, ke, musuh, .. } => {
                (j.gerak, j.sasaran, j.antre) = (di(dari).0 + Vec3::Y * 22.0, di(ke).0 + Vec3::Y * 22.0, antre(musuh));
            }
            Tujuan::Pertahankan { di: w, musuh, .. } => (j.sasaran, j.antre) = (di(w).0, antre(musuh)),
            Tujuan::Kejar { dari, .. } => {
                j.sasaran = di(dari).0;
                j.gerak = j.sasaran + Vec3::Y * 45.0;
            }
            Tujuan::Gelap { ke, detik, .. } => {
                j.sasaran = di(ke).0;
                j.sisa = self.batas_waktu(detik.max(6.0));
                // Jarak antar lentera harus selalu terkejar sebelum bekal habis.
                let n = (datar(k.pos, j.sasaran) / (detik.max(6.0) * 22.0).min(240.0)).ceil().clamp(1.0, 40.0) as usize;
                j.titik = (1..n).map(|i| k.pos.lerp(j.sasaran, i as f32 / n as f32)).map(|p| di_atas(k, p.x, p.z, 30.0)).collect();
            }
            Tujuan::Jemput { nomor, .. } => {
                let (p, r) = di((JenisTitik::Warga, nomor));
                (j.sasaran, j.jari) = (p, r.max(45.0));
            }
            Tujuan::Bos { .. } => j.sasaran = di((JenisTitik::Sarang, 0)).0,
        }
        j.total = j.antre.len().min(u16::MAX as usize) as u16;
    }

    pub(super) fn saat_tumbang(&mut self, k: &KonteksCerita, keluar: &mut Vec<PerintahCerita>) {
        keluar.push(PerintahCerita::BersihkanMusuh);
        let asal = match &self.jalan {
            Some(j) if j.siap => j.mulai,
            _ => k.medan.cari(JenisTitik::Desa, 0).map_or(k.pos, |t| t.pos),
        };
        let tuju = self.jalan.as_ref().map_or(asal + Vec3::Z, |j| j.sasaran);
        letakkan(k, asal, tuju, keluar);
        if let Some(j) = &mut self.jalan {
            j.ulang_tujuan();
        }
        self.akhiri_menara(keluar);
        self.sisi.lepas();
        warta(keluar, "Nagamu memulihkan diri. Ayo coba lagi.");
    }

    pub(super) fn langkah_misi(&mut self, dt: f32, k: &KonteksCerita, lalu: Vec3, keluar: &mut Vec<PerintahCerita>, g: &mut Kanvas) {
        if let Some((p, t)) = self.ajak {
            if t > dt {
                self.ajak = Some((p, t - dt));
            } else {
                return self.pergi_pulau(p, keluar);
            }
        }
        let Some(mut j) = self.jalan.take() else {
            self.info = InfoTujuan::default();
            let Some(i) = self.berikutnya() else { return };
            let Some(m) = self.daftar.get(i) else { return };
            if m.pulau != self.simpan.pulau {
                if m.pulau <= self.simpan.pulau_terbuka {
                    self.info.teks = format!("Cerita berlanjut di {}: buka Peta", sb_isi::pulau(m.pulau).nama);
                } else {
                    // Simpanan yang janggal tidak boleh membuat cerita terkunci.
                    self.simpan.pulau_terbuka = m.pulau.min(6);
                }
                return;
            }
            self.jeda -= dt;
            if self.jeda <= 0.0 {
                self.jalan = Some(Jalan { id: i as u8, ..Default::default() });
            }
            return;
        };
        let daftar = self.daftar;
        let Some(m) = daftar.get(j.id as usize) else { return };
        let Some(&t) = m.tujuan.get(j.ke) else { return self.selesai_misi(j.id, keluar) };
        if !j.disapa {
            j.disapa = true;
            if j.ke == 0 && !m.buka.is_empty() {
                keluar.push(PerintahCerita::Ucap(m.buka));
            }
            if let Some(s) = m.sela.get(j.ke).filter(|s| !s.is_empty()) {
                keluar.push(PerintahCerita::Ucap(s));
            }
        }
        if !j.siap {
            self.siapkan(&mut j, t, k);
        }
        let level = self.level_musuh(self.daftar.iter().take(j.id as usize).filter(|x| x.pulau == m.pulau).count());
        let jauh = datar(k.pos, j.sasaran);
        j.sejak += dt;
        let mut info = InfoTujuan { pos: Some(j.sasaran), ..Default::default() };
        let mut selesai = false;
        let mut gagal = false;
        // Gelombang berikutnya hanya setelah yang lama habis.
        let gelombang = |j: &mut Jalan, n: usize, keluar: &mut Vec<PerintahCerita>| {
            let n = n.clamp(1, 5).min(j.antre.len());
            if n > 0 {
                munculkan(k, j.antre.drain(..n), level, keluar);
                j.sejak = 0.0;
            }
        };
        let bersih = |j: &Jalan| k.musuh_hidup == 0 && j.sejak > 1.5;
        let teks = match t {
            Tujuan::Ke { teks, .. } => {
                selesai = jauh < j.jari;
                g.tiang(j.sasaran, j.jari);
                teks
            }
            Tujuan::Kalahkan { teks, .. } => {
                if !j.tiba && jauh < 220.0 {
                    (j.tiba, j.sejak) = (true, 9.0);
                    self.kosongkan_penjaga(keluar);
                }
                if j.tiba && jauh > 900.0 {
                    // Musuh yang tertinggal jauh tidak boleh menyandera misi.
                    self.kosongkan(keluar);
                    j.ulang_tujuan();
                } else if j.tiba && bersih(&j) {
                    if j.antre.is_empty() { selesai = true } else { gelombang(&mut j, 5, keluar) }
                }
                if !j.tiba {
                    g.tiang(j.sasaran, 60.0);
                }
                info.kemajuan = Some((j.mati.min(j.total), j.total));
                info.lawan = j.tiba;
                teks
            }
            Tujuan::Kumpul { detik, teks, .. } => {
                j.tiba |= jauh < 300.0;
                // lentera mana pun boleh diambil dulu; yang ditunjuk selalu yang terdekat
                if let Some(n) = (j.i..j.titik.len()).find(|&n| jarak_ruas(j.titik[n], lalu, k.pos) < 28.0) {
                    j.titik.swap(j.i, n);
                    j.i += 1;
                    self.catat_harian(Tugas::Lentera, 1);
                    keluar.push(PerintahCerita::Bunyi(sb_kontrak::Bunyi::Lentera));
                }
                selesai = j.i >= j.titik.len();
                if detik > 0.0 && j.tiba {
                    j.sisa -= dt;
                    gagal = !selesai && j.sisa <= 0.0;
                    info.sisa = Some(j.sisa.max(0.0));
                }
                for p in j.titik.iter().skip(j.i) {
                    g.benda(Benda::Lentera, *p, 4.0, EMAS, 1.0);
                }
                let lurus = |p: &Vec3| p.distance(k.pos) - 60.0 * (*p - k.pos).normalize_or_zero().dot(k.kecepatan.normalize_or_zero());
                info.pos = j.titik.iter().skip(j.i).min_by(|a, b| lurus(a).total_cmp(&lurus(b))).copied();
                info.kemajuan = Some((j.i as u16, j.titik.len() as u16));
                teks
            }
            Tujuan::Gerbang { teks, .. } => {
                let lebar = 25.0 + self.simpan.penunggang[0] as f32 * 1.5 + 4.0 * j.ulang.min(5) as f32;
                // melompati satu gerbang masih diterima, supaya sekali meleset tidak perlu berputar balik
                if let Some(n) = (j.i..(j.i + 2).min(j.titik.len())).find(|&n| jarak_ruas(j.titik[n], lalu, k.pos) < lebar) {
                    j.i = n + 1;
                    keluar.push(PerintahCerita::Bunyi(sb_kontrak::Bunyi::Gerbang));
                }
                selesai = j.i >= j.titik.len();
                // Waktu baru berjalan dari gerbang pertama.
                if j.i > 0 {
                    j.sisa -= dt;
                    gagal = !selesai && j.sisa <= 0.0;
                }
                gambar_gerbang(g, &j.titik, j.i);
                info.pos = j.titik.get(j.i).copied();
                info.sisa = Some(j.sisa.max(0.0));
                info.kemajuan = Some((j.i as u16, j.titik.len() as u16));
                teks
            }
            Tujuan::Kawal { teks, .. } => {
                let dekat = datar(k.pos, j.gerak) < 130.0;
                if dekat {
                    if !std::mem::replace(&mut j.tiba, true) {
                        self.kosongkan_penjaga(keluar);
                    }
                    j.gerak = j.gerak.move_towards(j.sasaran, 18.0 * dt);
                }
                let sampai = j.gerak.distance(j.sasaran) < 1.0;
                if j.tiba && dekat && !j.antre.is_empty() && (bersih(&j) || sampai) && j.sejak > 6.0 {
                    let n = (j.total as usize).div_ceil(3);
                    gelombang(&mut j, n, keluar);
                }
                if sampai {
                    j.maju += dt;
                }
                selesai = sampai && j.antre.is_empty() && (bersih(&j) || j.maju > 45.0);
                g.benda(Benda::Lentera, j.gerak, 9.0, EMAS, 1.0);
                g.tiang(j.sasaran - Vec3::Y * 22.0, 35.0);
                info.pos = Some(j.gerak);
                info.lawan = sampai;
                teks
            }
            Tujuan::Pertahankan { detik, teks, .. } => {
                if !j.tiba && jauh < 220.0 {
                    j.tiba = true;
                    self.kosongkan_penjaga(keluar);
                }
                if j.tiba && jauh < 350.0 {
                    j.maju += dt;
                    if !j.antre.is_empty() && j.sejak > 3.0 && (k.musuh_hidup == 0 || j.sejak > 14.0) {
                        gelombang(&mut j, 4, keluar);
                    }
                }
                selesai = j.tiba && j.maju >= detik;
                if selesai {
                    self.kosongkan(keluar);
                }
                g.tiang(j.sasaran, 70.0);
                info.sisa = j.tiba.then(|| (detik - j.maju).max(0.0));
                teks
            }
            Tujuan::Kejar { detik, teks, .. } => {
                let dulu = j.gerak;
                if !j.tiba {
                    // menunggu sambil membelakangi pengejarnya, siap kabur
                    j.laju = (j.gerak - k.pos) * Vec3::new(1.0, 0.0, 1.0);
                }
                j.tiba |= datar(k.pos, j.gerak) < 250.0;
                if j.tiba {
                    let s = j.sejak * 0.13;
                    let tuju = keliling(k, j.sasaran, s, 190.0 + (s * 4.0).sin() * 50.0, 45.0 + (s * 7.0).sin() * 18.0);
                    j.gerak = j.gerak.move_towards(tuju, 28.0 * dt);
                    if j.gerak.distance(k.pos) < 90.0 {
                        j.maju += dt;
                    }
                }
                selesai = j.maju >= detik;
                let putaran = hadap_terbang(&mut j.laju, &mut j.miring, (j.gerak - dulu) / dt.max(1e-4), dt);
                // sesekali naganya meraung ke arah pengejar
                let raung = (j.sejak % 13.0 - 10.0) / 2.4;
                let aksi = if j.tiba && (0.0..1.0).contains(&raung) { [2.0, raung] } else { [0.0; 2] };
                g.taruh(j.gerak, Gambar::Sosok { jenis: Sosok::SiTopeng, pos: j.gerak, putaran, skala: 6.0, fase: j.sejak, luka: 0.0, warna: [1.0; 4], nyala: 0.6, aksi });
                info.pos = Some(j.gerak);
                info.kemajuan = Some((j.maju as u16, detik.ceil() as u16));
                teks
            }
            Tujuan::Gelap { detik, teks, .. } => {
                let penuh = self.batas_waktu(detik.max(6.0)) * (1.0 + 0.3 * j.ulang.min(8) as f32);
                j.sisa -= dt;
                if j.titik.get(j.i).is_some_and(|p| jarak_ruas(*p, lalu, k.pos) < 28.0) {
                    (j.i, j.sisa) = (j.i + 1, penuh);
                    keluar.push(PerintahCerita::Bunyi(sb_kontrak::Bunyi::Lentera));
                }
                selesai = jauh < j.jari;
                gagal = !selesai && j.sisa <= 0.0;
                g.taruh(k.pos, Gambar::Tirai { warna: [0.03, 0.02, 0.12, 0.55 * (1.0 - (j.sisa / penuh).clamp(0.0, 1.0))] });
                for p in j.titik.iter().skip(j.i) {
                    g.benda(Benda::Lentera, *p, 5.0, EMAS, 1.0);
                }
                g.tiang(j.sasaran, j.jari);
                info.pos = j.titik.get(j.i).copied().or(Some(j.sasaran));
                info.sisa = Some(j.sisa.max(0.0));
                teks
            }
            Tujuan::Jemput { siapa, teks, .. } => {
                // Berputar rendah cukup lama juga dihitung, kalau tanahnya tidak bisa didarati.
                if jauh < 120.0 {
                    j.maju += dt;
                }
                // mendarat di dekatnya sudah cukup, ia yang berlari menghampiri
                selesai = (k.di_tanah && jauh < 100.0) || j.maju > 14.0;
                penunggu(g, siapa, j.sasaran, k.pos, j.sejak);
                g.benda(Benda::Lentera, j.sasaran + Vec3::Y * 7.0, 2.0, EMAS, 1.0);
                g.tiang(j.sasaran, j.jari);
                teks
            }
            Tujuan::Bos { bos, teks } => {
                selesai = k.kejadian.contains(&KejadianTempur::BosKalah(bos));
                // Bos yang hilang tanpa dikalahkan harus muncul lagi, kalau tidak misinya buntu.
                if j.tiba && !selesai && bersih(&j) && j.sejak > 2.5 {
                    j.tiba = false;
                }
                if !j.tiba && jauh < 400.0 {
                    (j.tiba, j.sejak) = (true, 0.0);
                    self.kosongkan_penjaga(keluar);
                    keluar.push(PerintahCerita::MunculkanBos { bos, pos: j.sasaran + Vec3::Y * 40.0, level });
                } else if j.tiba && jauh > 1400.0 {
                    self.kosongkan(keluar);
                    j.tiba = false;
                }
                info.lawan = j.tiba;
                if !j.tiba {
                    g.tiang(j.sasaran, 80.0);
                }
                teks
            }
        };
        info.teks = teks.to_string();
        self.info = info;
        if gagal {
            letakkan(k, j.mulai, j.sasaran, keluar);
            warta(keluar, "Waktunya habis. Sekali lagi!");
            let (mulai, id, ke) = (j.mulai, j.id, j.ke);
            let ulang = j.ulang.saturating_add(1);
            j = Jalan { id, ke, ulang, disapa: true, ..Default::default() };
            // Disusun dari titik mulai semula, bukan dari tempat gagal.
            self.siapkan(&mut j, t, &KonteksCerita { pos: mulai, ..*k });
            j.sisa *= 1.0 + 0.3 * ulang.min(8) as f32;
        }
        if selesai {
            self.catat_harian(Tugas::Tujuan, 1);
            j = Jalan { id: j.id, ke: j.ke + 1, ..Default::default() };
            if j.ke >= m.tujuan.len() {
                return self.selesai_misi(j.id, keluar);
            }
        }
        self.jalan = Some(j);
    }

    fn selesai_misi(&mut self, id: u8, keluar: &mut Vec<PerintahCerita>) {
        let Some(m) = self.daftar.get(id as usize) else { return };
        let ulang = self.simpan.misi_selesai.contains(&id);
        let Hadiah { xp, sisik, inti, naga, pusaka } = m.hadiah;
        let sisik = sisik.saturating_mul(4 + self.simpan.gerhana.min(5) as u32) / if ulang { 16 } else { 4 };
        let sisik = self.beri_sisik(sisik);
        let mut baris = vec![("Sisik".into(), format!("+{sisik}")), ("Pengalaman".into(), format!("+{xp}"))];
        let mut naga_baru = None;
        if !ulang {
            self.simpan.misi_selesai.push(id);
            if self.simpan.misi_selesai.len() % 3 == 0 {
                self.simpan.poin = self.simpan.poin.saturating_add(1);
            }
        }
        self.beri_xp(xp, keluar);
        if !ulang {
            if let Some(u) = inti {
                self.beri_inti(u, 1);
                baris.push(("Inti".into(), format!("{u:?}")));
            }
            let janji = sb_isi::NAGA.iter().enumerate().filter(|(_, n)| n.dapat == sb_kontrak::isi::CaraDapat::Misi(id)).map(|(i, _)| i as u8);
            for n in naga.into_iter().chain(janji).collect::<Vec<_>>() {
                if self.beri_naga(n) {
                    naga_baru = Some(n);
                }
            }
            if let Some(p) = pusaka
                && self.beri_pusaka(p)
            {
                baris.push(("Pusaka".into(), sb_isi::PUSAKA.get(p as usize).map_or("baru", |d| d.nama).into()));
            }
        }
        if !m.tutup.is_empty() {
            keluar.push(PerintahCerita::Ucap(m.tutup));
        }
        self.catat_harian(Tugas::Misi, 1);
        keluar.push(PerintahCerita::Hasil(HasilUi { judul: m.nama.into(), kalimat: m.ringkas.into(), baris, naga_baru, gagal: false }));
        let tuntas = |p: u8| self.daftar.iter().enumerate().filter(|(_, x)| x.pulau == p).all(|(i, _)| self.simpan.misi_selesai.contains(&(i as u8)));
        let pulau_tuntas = !ulang && tuntas(m.pulau);
        if self.berikutnya().is_none() {
            if !self.simpan.tamat {
                warta(keluar, "Seribu pelita menyala. Cerita tamat, dan langit masih terbuka untukmu.");
            }
            self.simpan.tamat = true;
        } else if pulau_tuntas && m.pulau < 6 {
            let p = m.pulau + 1;
            self.simpan.pulau_terbuka = self.simpan.pulau_terbuka.max(p);
            warta(keluar, format!("Jalan ke {} terbuka. Kita berangkat sebentar lagi.", sb_isi::pulau(p).nama));
            self.ajak = Some((p, 10.0));
        }
        (self.jalan, self.jeda, self.info) = (None, 4.0, InfoTujuan::default());
        keluar.extend([PerintahCerita::SegarkanFormasi, PerintahCerita::Simpan]);
    }
}

fn letakkan(k: &KonteksCerita, asal: Vec3, tuju: Vec3, keluar: &mut Vec<PerintahCerita>) {
    let mut pos = di_atas(k, asal.x, asal.z, 30.0);
    pos.y = pos.y.max(asal.y);
    keluar.push(PerintahCerita::Letakkan { pos, hadap: (tuju.x - pos.x).atan2(tuju.z - pos.z) });
}

pub(super) fn gambar_gerbang(g: &mut Kanvas, titik: &[Vec3], ke: usize) {
    for (n, p) in titik.iter().enumerate().skip(ke).take(8) {
        let maju = titik.get(n + 1).map_or(*p - titik.get(n.wrapping_sub(1)).copied().unwrap_or(*p - Vec3::Z), |q| *q - *p);
        let putaran = glam::Quat::from_rotation_y(maju.x.atan2(maju.z));
        let (warna, nyala) = if n == ke { (EMAS, 1.0) } else { (REDUP, 0.15) };
        g.taruh(*p, Gambar::Benda { jenis: Benda::Gerbang, pos: *p, putaran, skala: Vec3::splat(23.0), warna, nyala });
    }
}

/// Arah hadap penunggang yang terbang dengan laju `v`: mengikuti gerak sebenarnya, mendongak saat menanjak, miring ke dalam tikungan.
fn hadap_terbang(laju: &mut Vec3, miring: &mut f32, v: Vec3, dt: f32) -> glam::Quat {
    let sudut = |a: Vec3| a.x.atan2(a.z);
    let lama = sudut(*laju);
    if v.is_finite() && v.length() > 0.5 {
        *laju = if laju.length_squared() < 0.01 { v } else { laju.lerp(v, 1.0 - (-2.2 * dt).exp()) };
    }
    let belok = (sudut(*laju) - lama + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    *miring = sb_kontrak::hitung::redam(*miring, (-belok / dt.max(1e-3) * 0.9).clamp(-0.65, 0.65), 2.0, dt);
    let dongak = laju.y.atan2(datar(*laju, Vec3::Y * laju.y).max(1e-3)).clamp(-0.5, 0.5);
    glam::Quat::from_rotation_y(sudut(*laju)) * glam::Quat::from_rotation_x(-dongak) * glam::Quat::from_rotation_z(*miring)
}

/// Orang yang menunggu dijemput: menghadap naga yang datang, badannya ikut bergoyang menahan rindu.
fn penunggu(g: &mut Kanvas, siapa: &str, pos: Vec3, naga: Vec3, waktu: f32) {
    let mut tokoh = |jenis: Sosok, tinggi: f32| {
        let arah = naga - pos;
        // yang dijemput mengangkat lentera, Nenek Wulan mengulurkan tangan begitu naganya dekat
        let putaran_waktu = (waktu / 6.0).fract();
        let aksi = if arah.length() < 45.0 && putaran_waktu < 0.8 { [1.0, putaran_waktu / 0.8] } else { [0.0; 2] };
        g.taruh(pos, Gambar::Sosok { jenis, pos, putaran: glam::Quat::from_rotation_y(arah.x.atan2(arah.z)), skala: tinggi, fase: waktu, luka: 0.0, warna: [1.0; 4], nyala: 0.8, aksi });
    };
    match siapa {
        "Nenek Wulan" => return tokoh(Sosok::Wulan, 3.2),
        "Raka" => return tokoh(Sosok::Raka, 2.7),
        "Semua yang menunggu" => tokoh(Sosok::Raka, 2.7),
        _ => {}
    }
    let mut tegak = |jenis: Benda, geser: Vec3, tinggi: f32, fase: f32| {
        let p = pos + geser;
        let arah = naga - p;
        let goyang = (waktu * 1.7 + fase).sin() * 0.05;
        let putaran = glam::Quat::from_rotation_y(arah.x.atan2(arah.z)) * glam::Quat::from_rotation_z(goyang);
        g.taruh(p, Gambar::Benda { jenis, pos: p, putaran, skala: Vec3::splat(tinggi), warna: [1.0; 4], nyala: 0.8 });
    };
    match siapa {
        "Semua yang menunggu" => {
            for i in 0..11 {
                let a = i as f32 * 2.4;
                let r = 3.0 + (i as f32).sqrt() * 2.6;
                tegak(Benda::Orang, Vec3::new(a.sin() * r, 0.0, a.cos() * r), 2.7 + (i % 3) as f32 * 0.25, a);
            }
        }
        _ => tegak(Benda::Orang, Vec3::ZERO, 3.0, 0.0),
    }
}
