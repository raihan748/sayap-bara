//! Level, ikatan, evolusi, pusaka, penunggang, bangunan, dan angka petarung.
use sb_isi::aturan;
use super::*;
use sb_isi::aturan::Tugas;
use sb_kontrak::Unsur;
use sb_kontrak::isi::Tujuan;
use sb_kontrak::simpan::NagaPunya;

pub const LEVEL_MAKS: u8 = 40;
/// Level jalur cerita saat tiap pulau tamat.
const TAMAT: [u8; 7] = [7, 12, 16, 20, 24, 28, 32];
/// Perkiraan XP satu pulau selama data misinya belum lengkap.
const XP_CONTOH: [u32; 7] = [1800, 2500, 2800, 3200, 3600, 4000, 4400];
const BANGUNAN_CADANGAN: [u32; 3] = [200, 500, 900];
const NAMA_BANGUNAN: [&str; 8] = ["Kandang", "Pandai Pusaka", "Dapur", "Menara Angin", "Balai Gamelan", "Kebun", "Perpustakaan Lontar", "Altar"];

/// XP yang wajib didapat dari cerita di satu pulau: hadiah misi dan musuh yang harus dikalahkan.
fn xp_pulau(p: u8) -> u32 {
    let misi: Vec<_> = sb_isi::MISI.iter().filter(|m| m.pulau == p).collect();
    if misi.len() < 6 {
        return XP_CONTOH.get(p as usize).copied().unwrap_or(4400);
    }
    let musuh = |t: &Tujuan| match *t {
        Tujuan::Kalahkan { musuh, .. } | Tujuan::Kawal { musuh, .. } => musuh.iter().map(|&(j, n)| sb_isi::musuh(j).xp * n as u32).sum(),
        _ => 0u32,
    };
    misi.iter().map(|m| m.hadiah.xp + m.tujuan.iter().map(musuh).sum::<u32>()).sum()
}

/// XP dari `level` ke level berikutnya. Kurvanya diturunkan dari data misi supaya selalu cocok.
pub fn xp_perlu(level: u8) -> u32 {
    let p = TAMAT.iter().position(|&t| level < t).unwrap_or(6);
    let awal = if p == 0 { 1 } else { TAMAT.get(p - 1).copied().unwrap_or(28) };
    let n = (TAMAT.get(p).copied().unwrap_or(32) - awal) as u32;
    (xp_pulau(p as u8) / n.max(1)).max(10)
}

/// Membereskan simpanan yang janggal tanpa membuang kemajuan.
pub(super) fn rapikan(s: &mut Simpanan) {
    if s.punya(0).is_none() {
        s.naga.insert(0, NagaPunya { id: 0, ..Default::default() });
    }
    for n in &mut s.naga {
        (n.level, n.ikatan, n.tahap) = (n.level.clamp(1, LEVEL_MAKS), n.ikatan.clamp(1, 10), n.tahap.min(2));
    }
    for i in 0..3 {
        let sah = s.formasi.get(i).copied().flatten().filter(|&id| s.punya(id).is_some() && !s.formasi.iter().take(i).any(|x| *x == Some(id)));
        if let Some(f) = s.formasi.get_mut(i) {
            *f = sah;
        }
    }
    if s.formasi.iter().all(Option::is_none) {
        s.formasi[0] = Some(0);
    }
    s.pulau_terbuka = s.pulau_terbuka.min(6);
    s.pulau = s.pulau.min(s.pulau_terbuka);
    s.gerhana = s.gerhana.min(5);
    s.bangunan = s.bangunan.map(|b| b.min(3));
    s.penunggang = s.penunggang.map(|b| b.min(5));
    for t in &mut s.telur {
        t.sisa = if t.sisa.is_finite() { t.sisa.clamp(0.0, 50_000.0) } else { 5000.0 };
    }
    s.jelajah.retain(|j| j.mulai.is_finite());
    if !s.waktu_main.is_finite() {
        s.waktu_main = 0.0;
    }
}

impl Cerita {
    fn naga_mut(&mut self, id: u8) -> Option<&mut NagaPunya> {
        self.simpan.naga.iter_mut().find(|n| n.id == id)
    }

    pub(super) fn beri_sisik(&mut self, n: u32) -> u32 {
        let n = n.saturating_add(n / 20 * self.simpan.penunggang[2] as u32);
        self.simpan.sisik = self.simpan.sisik.saturating_add(n);
        n
    }

    pub(super) fn beri_inti(&mut self, u: Unsur, n: u16) {
        if let Some(i) = self.simpan.inti.get_mut(u as usize) {
            *i = i.saturating_add(n);
        }
    }

    /// Penuh untuk formasi, 60% untuk yang di kandang; Altar tingkat 3 menaikkannya menjadi 90%.
    pub(super) fn beri_xp(&mut self, xp: u32, keluar: &mut Vec<PerintahCerita>) {
        let masakan = if self.simpan.bangunan[2] >= 3 { xp / 10 } else { 0 };
        let xp = xp.saturating_add(xp / 20 * self.simpan.bangunan[6] as u32).saturating_add(masakan);
        let porsi = if self.simpan.bangunan[7] >= 3 { 9 } else { 6 };
        let formasi = self.simpan.formasi;
        let mut naik = None;
        for n in &mut self.simpan.naga {
            if n.level >= LEVEL_MAKS {
                continue;
            }
            let di_formasi = formasi.contains(&Some(n.id));
            n.xp = n.xp.saturating_add(if di_formasi { xp } else { (xp as u64 * porsi / 10) as u32 });
            while n.level < LEVEL_MAKS && n.xp >= xp_perlu(n.level) {
                n.xp -= xp_perlu(n.level);
                n.level += 1;
                if di_formasi {
                    naik = Some((n.id, n.level));
                }
            }
        }
        if let Some((id, level)) = naik {
            warta(keluar, format!("{} naik ke level {level}!", sb_isi::naga(id).nama));
            keluar.push(PerintahCerita::SegarkanFormasi);
        }
    }

    pub(super) fn beri_ikatan(&mut self, id: u8, n: u32) {
        let Some(g) = self.naga_mut(id) else { return };
        g.ikatan_xp = g.ikatan_xp.saturating_add(n);
        while g.ikatan < 10 && g.ikatan_xp >= g.ikatan as u32 * 100 {
            g.ikatan_xp -= g.ikatan as u32 * 100;
            g.ikatan += 1;
        }
    }

    /// Naga baru datang mendekati level pulau. Salah bila sudah dimiliki atau nomornya tidak dikenal.
    pub(super) fn beri_naga(&mut self, id: u8) -> bool {
        if id as usize >= sb_isi::NAGA.len() || self.simpan.punya(id).is_some() {
            return false;
        }
        let level = MASUK.get(self.simpan.pulau as usize).copied().unwrap_or(1).saturating_sub(1).max(1);
        self.simpan.naga.push(NagaPunya { id, level, ikatan: 1, ..Default::default() });
        if let Some(kosong) = self.simpan.formasi.iter_mut().find(|f| f.is_none()) {
            *kosong = Some(id);
        }
        true
    }

    pub(super) fn beri_pusaka(&mut self, p: u8) -> bool {
        let baru = (p as usize) < sb_isi::PUSAKA.len() && !self.simpan.pusaka.contains(&p);
        if baru {
            self.simpan.pusaka.push(p);
        }
        baru
    }

    pub(super) fn petarung(&self, id: u8) -> Option<Petarung> {
        let n = self.simpan.punya(id)?;
        let d = sb_isi::naga(id);
        let tumbuh = (1.0 + 0.09 * (n.level.clamp(1, LEVEL_MAKS) - 1) as f32) * (1.0 + 0.1 * n.tahap.min(2) as f32);
        let [berkah_serang, berkah_nyawa] = self.sesi.berkah.map(|b| 1.0 + 0.1 * b as f32);
        let bekal = if self.simpan.bangunan[2] >= 2 { 1.08 } else { 1.0 };
        let mut keahlian = d.keahlian;
        keahlian.kuat *= 1.0 + 0.03 * n.ikatan.saturating_sub(1) as f32;
        Some(Petarung {
            id,
            unsur: d.unsur,
            nyawa_maks: 100.0 * d.sifat.nyawa * tumbuh * (1.0 + 0.05 * self.simpan.bangunan[7] as f32) * bekal * berkah_nyawa,
            serang: 20.0 * d.serang * tumbuh * (1.0 + 0.04 * self.simpan.penunggang[1] as f32) * berkah_serang,
            keahlian,
            pusaka: n.pusaka.iter().flatten().filter_map(|&p| sb_isi::PUSAKA.get(p as usize).map(|d| d.efek)).collect(),
        })
    }

    fn bayar(&mut self, harga: u32, keluar: &mut Vec<PerintahCerita>) -> bool {
        let Some(sisa) = self.simpan.sisik.checked_sub(harga) else {
            warta(keluar, format!("Sisik kurang {} lagi.", harga - self.simpan.sisik));
            return false;
        };
        self.simpan.sisik = sisa;
        keluar.extend([PerintahCerita::SegarkanFormasi, PerintahCerita::Simpan]);
        true
    }

    pub(super) fn pilih_naga(&mut self, slot: u8, id: Option<u8>, keluar: &mut Vec<PerintahCerita>) {
        let s = &self.simpan;
        let slot = slot as usize;
        if slot >= 3 || id.is_some_and(|i| s.punya(i).is_none() || s.jelajah.iter().any(|j| j.naga == i)) {
            return warta(keluar, "Naga itu belum bisa dipilih.");
        }
        let mut f = s.formasi;
        let lama = f.get(slot).copied().flatten();
        // Naga yang sudah berbaris ditukar tempat, bukan digandakan.
        if let Some(x) = f.iter_mut().find(|x| id.is_some() && **x == id) {
            *x = lama;
        }
        if let Some(x) = f.get_mut(slot) {
            *x = id;
        }
        if f.iter().all(Option::is_none) {
            return warta(keluar, "Formasi butuh setidaknya satu naga.");
        }
        self.simpan.formasi = f;
        keluar.extend([PerintahCerita::SegarkanFormasi, PerintahCerita::Simpan]);
    }

    pub(super) fn beri_makan(&mut self, id: u8, keluar: &mut Vec<PerintahCerita>) {
        if self.simpan.punya(id).is_none_or(|n| n.ikatan >= 10) {
            return warta(keluar, "Ia sedang kenyang.");
        }
        if self.bayar(aturan::HARGA_MAKAN, keluar) {
            self.beri_ikatan(id, 50 + 13 * self.simpan.bangunan[2] as u32);
            self.catat_harian(Tugas::Makan, 1);
        }
    }

    pub(super) fn evolusi(&mut self, id: u8, keluar: &mut Vec<PerintahCerita>) {
        let Some(n) = self.simpan.punya(id) else { return warta(keluar, "Naga itu belum ikut bersamamu.") };
        let Some((level, harga, inti)) = aturan::syarat_evolusi(n.tahap, self.simpan.bangunan[7]) else { return warta(keluar, "Ia sudah mencapai wujud purba.") };
        let u = sb_isi::naga(id).unsur;
        if n.level < level {
            return warta(keluar, format!("Perlu level {level} untuk berevolusi."));
        }
        if self.simpan.inti.get(u as usize).is_none_or(|&i| i < inti) {
            return warta(keluar, format!("Perlu {inti} inti {u:?}. Cari di teka-teki lentera."));
        }
        if self.bayar(harga, keluar) {
            if let Some(i) = self.simpan.inti.get_mut(u as usize) {
                *i = i.saturating_sub(inti);
            }
            if let Some(n) = self.naga_mut(id) {
                n.tahap += 1;
            }
            warta(keluar, format!("{} berevolusi!", sb_isi::naga(id).nama));
        }
    }

    pub(super) fn pasang_pusaka(&mut self, id: u8, slot: u8, pusaka: Option<u8>, keluar: &mut Vec<PerintahCerita>) {
        if slot >= 3 || self.simpan.punya(id).is_none() || pusaka.is_some_and(|p| !self.simpan.pusaka.contains(&p)) {
            return warta(keluar, "Pusaka itu tidak bisa dipasang.");
        }
        // Satu pusaka hanya ada satu: memasangnya berarti memindahkannya.
        for x in self.simpan.naga.iter_mut().flat_map(|n| n.pusaka.iter_mut()) {
            if pusaka.is_some() && *x == pusaka {
                *x = None;
            }
        }
        if let Some(x) = self.naga_mut(id).and_then(|n| n.pusaka.get_mut(slot as usize)) {
            *x = pusaka;
        }
        keluar.extend([PerintahCerita::SegarkanFormasi, PerintahCerita::Simpan]);
    }

    pub(super) fn beli_pusaka(&mut self, p: u8, keluar: &mut Vec<PerintahCerita>) {
        let Some(d) = sb_isi::PUSAKA.get(p as usize).filter(|_| !self.simpan.pusaka.contains(&p)) else {
            return warta(keluar, "Pusaka itu tidak dijual.");
        };
        if self.bayar(aturan::harga_pusaka(d, self.simpan.bangunan[1]), keluar) {
            self.beri_pusaka(p);
        }
    }

    fn harga_bangunan(&self, n: usize) -> Option<u32> {
        let t = *self.simpan.bangunan.get(n)? as usize;
        sb_isi::BANGUNAN.get(n).map_or(BANGUNAN_CADANGAN, |d| d.harga).get(t).copied()
    }

    pub(super) fn bangun(&mut self, n: u8, keluar: &mut Vec<PerintahCerita>) {
        let n = n as usize;
        let Some(harga) = self.harga_bangunan(n) else { return warta(keluar, "Tidak ada yang bisa dibangun di situ.") };
        if self.bayar(harga, keluar)
            && let Some(b) = self.simpan.bangunan.get_mut(n)
        {
            *b += 1;
            let nama = NAMA_BANGUNAN.get(n).copied().unwrap_or("Bangunan");
            warta(keluar, format!("{nama} kini tingkat {b}."));
        }
    }

    pub(super) fn latih(&mut self, n: u8, keluar: &mut Vec<PerintahCerita>) {
        let poin = self.simpan.poin;
        match self.simpan.penunggang.get_mut(n as usize) {
            Some(c) if *c < aturan::BATAS_LATIH && poin > 0 => {
                *c += 1;
                self.simpan.poin = poin - 1;
                keluar.extend([PerintahCerita::SegarkanFormasi, PerintahCerita::Simpan]);
            }
            _ => warta(keluar, "Belum bisa melatih cabang itu."),
        }
    }

    pub(super) fn tiga_terdekat(&self) -> Vec<String> {
        let s = &self.simpan;
        // (seberapa dekat 0..1, kalimat)
        let mut c: Vec<(f32, String)> = vec![];
        for t in &s.telur {
            c.push((1.0 - (t.sisa / 8000.0).min(1.0), format!("{:.1} km lagi telur ini menetas.", t.sisa / 1000.0)));
        }
        for n in s.formasi.iter().flatten().filter_map(|&i| s.punya(i)).filter(|n| n.level < LEVEL_MAKS) {
            let perlu = xp_perlu(n.level);
            c.push((n.xp as f32 / perlu as f32, format!("{} XP lagi {} naik ke level {}.", perlu.saturating_sub(n.xp), sb_isi::naga(n.id).nama, n.level + 1)));
        }
        let pulau: Vec<usize> = (0..self.daftar.len()).filter(|&i| self.daftar.get(i).is_some_and(|m| m.pulau == s.pulau)).collect();
        let sisa = pulau.iter().filter(|&&i| !s.misi_selesai.contains(&(i as u8))).count();
        if sisa > 0 {
            c.push((1.0 - sisa as f32 / pulau.len() as f32, format!("Tinggal {sisa} misi lagi di {}.", sb_isi::pulau(s.pulau).nama)));
        }
        let menara = (0..8).filter(|&n| s.titik.contains(&sb_kontrak::simpan::kode_titik(s.pulau, JenisTitik::Menara, n))).count();
        if menara < 8 {
            c.push((menara as f32 / 8.0, format!("{} menara lagi dan {} terang seluruhnya.", 8 - menara, sb_isi::pulau(s.pulau).nama)));
        }
        let l = s.lentera % 7;
        c.push((l as f32 / 7.0, format!("{} lentera lagi di Pohon Lentera untuk hiasan baru.", 7 - l)));
        if let Some((i, h)) = (0..8).filter_map(|i| self.harga_bangunan(i).map(|h| (i, h))).min_by_key(|x| x.1) {
            let nama = NAMA_BANGUNAN.get(i).copied().unwrap_or("bangunan");
            let kalimat = if s.sisik >= h { format!("{nama} sudah bisa kamu tingkatkan.") } else { format!("{} Sisik lagi untuk {nama}.", h - s.sisik) };
            c.push(((s.sisik as f32 / h.max(1) as f32).min(1.0), kalimat));
        }
        c.push((0.0, "Masih ada peti tersembunyi yang menunggumu.".into()));
        c.sort_by(|a, b| b.0.total_cmp(&a.0));
        c.into_iter().take(3).map(|x| x.1).collect()
    }
}
