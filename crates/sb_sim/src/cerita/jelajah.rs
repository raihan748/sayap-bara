//! Isi sampingan pulau: menara, balapan, peti, teka-teki lentera, sarang naga.
use super::misi::gambar_gerbang;
use super::*;
use sb_kontrak::Bunyi;
use sb_kontrak::isi::{CaraDapat, Tujuan};
use sb_kontrak::simpan::kode_titik;
use sb_kontrak::tampil::{Benda, Papan};

#[derive(Default)]
pub(super) struct Sisi {
    /// Menara yang sedang diperebutkan dan detik sejak musuhnya muncul.
    rebut: Option<(u8, f32)>,
    /// Balapan: nomor, gerbang berikutnya, detik.
    lomba: Option<(u8, usize, f32)>,
    /// Balapan baru bisa mulai lagi setelah pemain menjauh dari garisnya.
    tahan: Option<u8>,
    /// Teka yang sedang dikerjakan, lentera menyala, lentera yang sedang disentuh.
    teka: (u8, usize, Option<usize>),
    /// Naga liar yang sedang berkeliling di dekat pemain: nomor, letak, dan arah hadapnya.
    pub liar: Vec<(u8, Vec3, f32)>,
    /// Naga yang sedang didekati dan detik kepercayaannya. Hanya satu naga dalam satu waktu.
    jinak: (u8, f32),
}

impl Sisi {
    pub fn lepas(&mut self) {
        (self.rebut, self.lomba) = (None, None);
        self.liar.clear();
    }
    /// Benar bila ada menara yang sedang direbut.
    pub fn lepas_rebut(&mut self) -> bool {
        self.rebut.take().is_some()
    }
}

impl Cerita {
    fn sudah(&self, jenis: JenisTitik, nomor: u8) -> bool {
        self.simpan.titik.contains(&kode_titik(self.simpan.pulau, jenis, nomor))
    }

    fn tandai(&mut self, jenis: JenisTitik, nomor: u8, keluar: &mut Vec<PerintahCerita>) {
        self.simpan.titik.push(kode_titik(self.simpan.pulau, jenis, nomor));
        keluar.extend([PerintahCerita::Bunyi(Bunyi::Hadiah), PerintahCerita::Simpan]);
    }

    pub(super) fn langkah_sisi(&mut self, dt: f32, k: &KonteksCerita, lalu: Vec3, keluar: &mut Vec<PerintahCerita>, g: &mut Kanvas) {
        let tujuan = self.jalan.as_ref().and_then(|j| self.daftar.get(j.id as usize)).map(|m| m.tujuan);
        // Selama misi meminta bertarung atau berpacu, sampingan tidak boleh mengganggu.
        let sibuk = tujuan.is_some() && self.info.pos.is_some_and(|p| datar(p, k.pos) < 500.0)
            && tujuan.is_some_and(|t| t.iter().any(|t| matches!(t, Tujuan::Kalahkan { .. } | Tujuan::Kawal { .. } | Tujuan::Pertahankan { .. } | Tujuan::Bos { .. })));
        let balapan_misi = self.info.sisa.is_some();
        let pulau = self.simpan.pulau;
        let titik = k.medan.titik();
        let mut saran: Option<(f32, Vec3, &str)> = None;
        self.sisi.liar.clear();
        if let Some((n, t)) = self.sisi.rebut {
            let jauh = k.medan.cari(JenisTitik::Menara, n).map_or(f32::MAX, |m| datar(m.pos, k.pos));
            if jauh > 600.0 {
                keluar.push(PerintahCerita::BersihkanMusuh);
                self.sisi.rebut = None;
            } else if k.musuh_hidup == 0 && t > 1.5 {
                self.sisi.rebut = None;
                self.tandai(JenisTitik::Menara, n, keluar);
                let s = self.beri_sisik(150);
                self.beri_xp(60, keluar);
                if (0..8).filter(|&i| self.sudah(JenisTitik::Menara, i)).count() % 2 == 0 {
                    self.simpan.poin = self.simpan.poin.saturating_add(1);
                }
                warta(keluar, format!("Menara menyala! +{s} Sisik."));
            } else {
                self.sisi.rebut = Some((n, t + dt));
                if !balapan_misi {
                    self.info = InfoTujuan { teks: "Kalahkan penjaga menara".into(), pos: k.medan.cari(JenisTitik::Menara, n).map(|m| m.pos), lawan: true, ..Default::default() };
                }
            }
        }
        for t in titik {
            let jauh = datar(t.pos, k.pos);
            if jauh > JARAK_GAMBAR && saran.is_some_and(|s| s.0 <= jauh) {
                continue;
            }
            let n = t.nomor;
            let selesai = self.sudah(t.jenis, n);
            let mut ajakan = None;
            match t.jenis {
                JenisTitik::Menara => {
                    g.benda(Benda::Menara, t.pos, 30.0, if selesai { EMAS } else { REDUP }, if selesai { 1.0 } else { 0.05 });
                    if !selesai {
                        ajakan = Some("Rebut menara cahaya");
                        if jauh < 120.0 && !sibuk && self.sisi.rebut.is_none() && k.musuh_hidup == 0 {
                            let jenis = sb_isi::pulau(pulau).musuh;
                            let jumlah = 3 + pulau as usize / 2;
                            munculkan(k, (0..jumlah).filter_map(|i| jenis.get((i + n as usize) % jenis.len().max(1)).copied()), self.level_musuh(3), keluar);
                            self.sisi.rebut = Some((n, 0.0));
                            warta(keluar, "Menara ini dijaga bayangan!");
                        }
                    }
                }
                JenisTitik::Peti if !selesai => {
                    ajakan = Some("Cari peti tersembunyi");
                    g.benda(Benda::Peti, t.pos, 5.0, EMAS, 0.4);
                    // Perpustakaan Lontar menandai letaknya dari jauh.
                    if self.simpan.bangunan[6] >= 2 {
                        g.tiang(t.pos, 9.0);
                    }
                    if jauh < t.jari.clamp(14.0, 30.0) && (k.pos.y - t.pos.y).abs() < 28.0 {
                        self.tandai(JenisTitik::Peti, n, keluar);
                        self.buka_peti(n, keluar);
                    }
                }
                JenisTitik::Balapan => {
                    let gerbang = k.medan.gerbang(n);
                    if gerbang.len() < 2 {
                        continue;
                    }
                    g.benda(Benda::Gerbang, t.pos, 20.0, EMAS, 0.5);
                    if self.simpan.rekor.iter().all(|r| r.0 != kode_titik(pulau, t.jenis, n)) {
                        ajakan = Some("Coba balapan gerbang");
                    }
                    if self.sisi.tahan == Some(n) && jauh > 120.0 {
                        self.sisi.tahan = None;
                    }
                    if jauh < 40.0 && self.sisi.lomba.is_none() && self.sisi.tahan != Some(n) && !balapan_misi {
                        self.sisi.lomba = Some((n, 0, 0.0));
                        self.sisi.tahan = Some(n);
                        warta(keluar, "Balapan dimulai!");
                    }
                }
                JenisTitik::Teka if !selesai => {
                    ajakan = Some("Pecahkan teka-teki lentera");
                    self.teka(n, t.pos, jauh, k, keluar, g);
                }
                JenisTitik::SarangNaga => {
                    let liar = (0..sb_isi::NAGA.len() as u8).find(|&i| sb_isi::naga(i).dapat == CaraDapat::Jinak { pulau, nomor: n });
                    let Some(id) = liar.filter(|&i| self.simpan.punya(i).is_none()) else { continue };
                    ajakan = Some("Jinakkan naga liar");
                    if self.simpan.bangunan[6] >= 3 {
                        g.tiang(t.pos, 24.0);
                    }
                    if jauh <= JARAK_GAMBAR {
                        let sudut = k.waktu * 0.22 + n as f32;
                        let mut pos = keliling(k, t.pos, sudut, 70.0, 45.0);
                        // tinggi tetap sepanjang lingkaran, supaya terbangnya tidak ikut naik turun bukit
                        pos.y = (0..8).map(|i| keliling(k, t.pos, i as f32 * 0.785, 70.0, 45.0).y).fold(pos.y, f32::max);
                        self.sisi.liar.push((id, pos, sudut + std::f32::consts::FRAC_PI_2));
                        g.taruh(pos, Gambar::Papan { jenis: Papan::Cahaya, pos, jari: 15.0, putar: 0.0, warna: [1.0, 0.78, 0.35, 0.22], nyala: 0.6 });
                        let dekat = pos.distance(k.pos) < 45.0;
                        if dekat && self.sisi.jinak.0 != id {
                            self.sisi.jinak = (id, 0.0);
                        }
                        let yakin = &mut self.sisi.jinak.1;
                        if self.sisi.jinak.0 != id {
                            // naga lain yang sedang didekati; kemajuannya jangan disentuh
                        } else if dekat {
                            *yakin += dt;
                            if !balapan_misi {
                                self.info = InfoTujuan { teks: format!("Terbang di sisi {}", sb_isi::naga(id).nama), kemajuan: Some((*yakin as u16, 20)), pos: Some(pos), ..Default::default() };
                            }
                        } else {
                            *yakin = (*yakin - dt * 0.5).max(0.0);
                        }
                        if self.sisi.jinak.0 == id && self.sisi.jinak.1 >= 20.0 && self.beri_naga(id) {
                            self.tandai(JenisTitik::SarangNaga, n, keluar);
                            warta(keluar, format!("{} kini percaya padamu dan ikut terbang!", sb_isi::naga(id).nama));
                            keluar.push(PerintahCerita::SegarkanFormasi);
                        }
                    }
                }
                _ => {}
            }
            if let Some(a) = ajakan
                && saran.is_none_or(|s| jauh < s.0)
            {
                saran = Some((jauh, t.pos, a));
            }
        }
        self.lomba(dt, k, lalu, keluar, g);
        // Tanpa misi pun pemain tahu mau ke mana.
        if self.info.teks.is_empty()
            && let Some((_, pos, teks)) = saran
        {
            self.info = InfoTujuan { teks: teks.into(), pos: Some(pos), ..Default::default() };
        }
    }

    fn buka_peti(&mut self, n: u8, keluar: &mut Vec<PerintahCerita>) {
        let pulau = self.simpan.pulau;
        match n % 15 {
            9 | 10 => {
                if let Some(p) = (0..sb_isi::PUSAKA.len().min(255) as u8).find(|p| !self.simpan.pusaka.contains(p)) {
                    self.beri_pusaka(p);
                    return warta(keluar, format!("Isi peti: pusaka {}!", sb_isi::PUSAKA.get(p as usize).map_or("", |d| d.nama)));
                }
            }
            11 | 12 => {
                let u = sb_isi::pulau(pulau).unsur;
                self.beri_inti(u, 1);
                return warta(keluar, format!("Isi peti: inti {u:?}."));
            }
            13 if self.beri_telur(kode_titik(pulau, JenisTitik::Peti, n)) => return warta(keluar, "Isi peti: sebutir telur hangat! Ajak ia terbang."),
            _ => {}
        }
        let s = self.beri_sisik(if n % 15 == 14 { 200 } else { 80 });
        warta(keluar, format!("Isi peti: {s} Sisik."));
    }

    fn teka(&mut self, n: u8, pusat: Vec3, jauh: f32, k: &KonteksCerita, keluar: &mut Vec<PerintahCerita>, g: &mut Kanvas) {
        if jauh > JARAK_GAMBAR {
            return;
        }
        let mut urut = [0usize, 1, 2, 3];
        let mut a = sb_kontrak::Acak::baru(kode_titik(self.simpan.pulau, JenisTitik::Teka, n));
        for i in (1..4).rev() {
            urut.swap(i, (a.f() * (i + 1) as f32) as usize % (i + 1));
        }
        if self.sisi.teka.0 != n && jauh < 100.0 {
            self.sisi.teka = (n, 0, None);
        }
        let (aktif, mut nyala, sentuh) = self.sisi.teka;
        let lentera: [Vec3; 4] = std::array::from_fn(|i| keliling(k, pusat, i as f32 * std::f32::consts::FRAC_PI_2, 40.0, 22.0));
        for (i, p) in lentera.iter().enumerate() {
            let menyala = aktif == n && urut.iter().take(nyala).any(|&u| u == i);
            g.benda(Benda::Lentera, *p, 5.0, if menyala { EMAS } else { REDUP }, if menyala { 1.0 } else { 0.1 });
        }
        if aktif != n {
            return;
        }
        let kini = lentera.iter().position(|p| p.distance(k.pos) < 18.0);
        if let Some(i) = kini.filter(|_| kini != sentuh)
            && !urut.iter().take(nyala).any(|&u| u == i)
        {
            nyala = if urut.get(nyala) == Some(&i) { nyala + 1 } else { 0 };
            keluar.push(PerintahCerita::Bunyi(if nyala > 0 { Bunyi::Lentera } else { Bunyi::Gerbang }));
        }
        self.sisi.teka = (n, nyala, kini);
        if nyala >= 4 {
            self.tandai(JenisTitik::Teka, n, keluar);
            let u = sb_isi::pulau(self.simpan.pulau).unsur;
            self.beri_inti(u, 1);
            let s = self.beri_sisik(100);
            warta(keluar, format!("Teka-teki terpecahkan! Inti {u:?} dan {s} Sisik."));
            self.sisi.teka = (n, 0, None);
        }
    }

    fn lomba(&mut self, dt: f32, k: &KonteksCerita, lalu: Vec3, keluar: &mut Vec<PerintahCerita>, g: &mut Kanvas) {
        let Some((n, mut i, mut t)) = self.sisi.lomba.take() else { return };
        let gerbang = k.medan.gerbang(n);
        let Some(&berikut) = gerbang.get(i) else { return };
        if i > 0 {
            t += dt;
        }
        if jarak_ruas(berikut, lalu, k.pos) < 24.0 + self.simpan.penunggang[0] as f32 * 1.5 {
            i += 1;
            keluar.push(PerintahCerita::Bunyi(Bunyi::Gerbang));
        }
        let panjang: f32 = gerbang.iter().zip(gerbang.iter().skip(1)).map(|(a, b)| a.distance(*b)).sum();
        if i >= gerbang.len() {
            // Emas, perak, perunggu.
            let medali = |w: f32| if w <= panjang / 34.0 { 3 } else if w <= panjang / 28.0 { 2 } else { 1 };
            let kode = kode_titik(self.simpan.pulau, JenisTitik::Balapan, n);
            let lama = self.simpan.rekor.iter().find(|r| r.0 == kode).map(|r| r.1);
            if lama.is_none_or(|l| t < l) {
                self.simpan.rekor.retain(|r| r.0 != kode);
                self.simpan.rekor.push((kode, t));
                let naik = medali(t) - lama.map_or(0, medali);
                let s = self.beri_sisik(naik * 60);
                let nama = ["perunggu", "perak", "emas"].get(medali(t) as usize - 1).copied().unwrap_or("emas");
                warta(keluar, format!("Rekor baru {t:.1} detik, medali {nama}. +{s} Sisik."));
                keluar.push(PerintahCerita::Simpan);
            } else {
                warta(keluar, format!("Selesai dalam {t:.1} detik. Rekormu masih bertahan."));
            }
            return;
        }
        // Menyerah diam-diam bila pemain pergi.
        if t > panjang / 12.0 + 20.0 || k.pos.distance(berikut) > 700.0 {
            return;
        }
        gambar_gerbang(g, gerbang, i);
        self.info = InfoTujuan { teks: "Lewati semua gerbang".into(), kemajuan: Some((i as u16, gerbang.len() as u16)), pos: gerbang.get(i).copied(), ..Default::default() };
        self.sisi.lomba = Some((n, i, t));
    }
}
