//! Membangun pulau sedikit demi sedikit supaya layar muat tetap hidup.
use crate::arunika::Arunika;
use crate::sebar::lebat;
use crate::{N, PARUH, Pohon, Pulau, Rumah, SEL, desa, sebar};
use sb_kontrak::hitung::{halus, jepit};
use sb_kontrak::matahari::arah_matahari;

/// Posisi matahari yang dihitung di tiap paruh hari.
const SURYA: usize = 14;
const PAD: usize = 3;
const BARIS_PER_LANGKAH: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kemajuan {
    Jalan(f32),
    Selesai,
}

enum Tahap {
    Tinggi(usize),
    Bahan(usize),
    Benda,
    Surya(usize),
    Selesai,
}

pub struct Pembangun {
    a: Arunika,
    nomor: u8,
    tahap: Tahap,
    tinggi: Vec<f32>,
    /// Ciri alam dari hitungan tinggi: sawah, karst, gunung, sungai. Disimpan supaya tidak dihitung dua kali.
    ciri: Vec<[u8; 4]>,
    rata: Vec<f32>,
    normal: Vec<u8>,
    bahan: Vec<u8>,
    surya: Vec<u8>,
    /// Selisih tinggi bayangan terhadap tanah pada posisi matahari sebelumnya.
    lalu: Vec<f32>,
    saat: Vec<f32>,
    penghalang: Vec<f32>,
    tanah: Vec<f32>,
    /// Benar bila keempat larik surya sedang disusun kolom demi kolom.
    melintang: bool,
    pohon: Vec<Pohon>,
    rumah: Vec<Rumah>,
    halangan: Vec<sb_kontrak::Halangan>,
}

impl Pembangun {
    pub fn baru(benih: u32) -> Self {
        Self {
            nomor: 0,
            a: Arunika::baru(benih),
            tahap: Tahap::Tinggi(0),
            tinggi: vec![0.0; (N + 1) * (N + 1)],
            ciri: vec![[0; 4]; (N + 1) * (N + 1)],
            rata: vec![],
            normal: vec![0; N * N * 4],
            bahan: vec![0; N * N * 4],
            surya: vec![0; N * N * 2],
            lalu: vec![],
            saat: vec![],
            penghalang: vec![],
            tanah: vec![],
            melintang: false,
            pohon: vec![],
            rumah: vec![],
            halangan: vec![],
        }
    }

    /// Pulau bernomor 0..7.
    pub fn untuk(nomor: u8) -> Self {
        Self { nomor, ..Self::baru(7341) }
    }

    pub fn langkah(&mut self) -> Kemajuan {
        match self.tahap {
            Tahap::Tinggi(j0) => {
                let j1 = (j0 + BARIS_PER_LANGKAH).min(N + 1);
                for j in j0..j1 {
                    for i in 0..=N {
                        let c = self.a.contoh(i as f32 * SEL - PARUH, j as f32 * SEL - PARUH);
                        self.tinggi[j * (N + 1) + i] = c.h;
                        self.ciri[j * (N + 1) + i] = [u8n(c.sawah), u8n(c.karst), u8n(c.gunung), u8n(c.sungai)];
                    }
                }
                if j1 > N {
                    self.rata = kabur(&self.tinggi, 9);
                    self.tahap = Tahap::Bahan(0);
                } else {
                    self.tahap = Tahap::Tinggi(j1);
                }
                Kemajuan::Jalan(0.42 * j1 as f32 / N as f32)
            }
            Tahap::Bahan(j0) => {
                let j1 = (j0 + BARIS_PER_LANGKAH).min(N);
                for j in j0..j1 {
                    self.baris_bahan(j);
                }
                self.tahap = if j1 == N { Tahap::Benda } else { Tahap::Bahan(j1) };
                Kemajuan::Jalan(0.42 + 0.33 * j1 as f32 / N as f32)
            }
            Tahap::Benda => {
                (self.rumah, self.halangan) = desa::susun(&self.a, &self.tinggi);
                self.pohon = sebar::tanam(&self.a, &self.tinggi, &self.bahan, &self.ciri, &self.rumah);
                self.siapkan_penghalang();
                self.lalu = vec![1.0; N * N];
                self.saat = vec![0.0; N * N];
                self.tahap = Tahap::Surya(0);
                Kemajuan::Jalan(0.82)
            }
            Tahap::Surya(k) => {
                self.sapu_surya(k);
                self.tahap = if k + 1 == SURYA * 2 { Tahap::Selesai } else { Tahap::Surya(k + 1) };
                Kemajuan::Jalan(0.82 + 0.18 * (k + 1) as f32 / (SURYA * 2) as f32)
            }
            Tahap::Selesai => Kemajuan::Selesai,
        }
    }

    /// Hanya sah sesudah `langkah` menjawab `Selesai`.
    pub fn jadi(mut self) -> Pulau {
        while self.langkah() != Kemajuan::Selesai {}
        Pulau {
            tinggi: self.tinggi,
            normal: self.normal,
            bahan: self.bahan,
            surya: self.surya,
            pohon: self.pohon,
            rumah: self.rumah,
            halangan: self.halangan,
            nomor: self.nomor,
            titik: vec![],
            gerbang: vec![],
        }
    }

    fn baris_bahan(&mut self, j: usize) {
        let w = N + 1;
        let at = |i: usize, j: usize| self.tinggi[j * w + i];
        let d = &self.a.derau;
        for i in 0..N {
            let (h00, h10, h01, h11) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
            let h = (h00 + h10 + h01 + h11) * 0.25;
            let gx = (h10 + h11 - h00 - h01) / (2.0 * SEL);
            let gz = (h01 + h11 - h00 - h10) / (2.0 * SEL);
            let l = 1.0 / (gx * gx + gz * gz + 1.0).sqrt();
            let q = (j * N + i) * 4;
            // cekungan lebih gelap, punggung lebih terang
            let dekat = {
                let (a, b, c, e) = (i.saturating_sub(2), (i + 3).min(N), j.saturating_sub(2), (j + 3).min(N));
                (at(a, j) + at(b, j) + at(i, c) + at(i, e)) * 0.25
            };
            let jauh = self.rata[j * w + i];
            let lubang = jepit(0.80 + (h - dekat) * 0.05 + (h - jauh) * 0.011, 0.25, 1.0);
            self.normal[q] = u8n(-gx * l * 0.5 + 0.5);
            self.normal[q + 1] = u8n(-gz * l * 0.5 + 0.5);
            self.normal[q + 2] = u8n(if h > 0.0 { lubang } else { 1.0 });
            self.normal[q + 3] = u8n((h + 14.0) / 18.0);

            if h < -2.5 {
                self.bahan[q + 1] = 255;
                continue;
            }
            let (x, z) = ((i as f32 + 0.5) * SEL - PARUH, (j as f32 + 0.5) * SEL - PARUH);
            let [sawah, karst, gunung, sungai] = self.ciri[j * w + i].map(|v| v as f32 / 255.0);
            let n = d.d2(x / 19.0 + 4.0, z / 19.0);
            let miring = 1.0 - l;
            let mut batu = halus(0.17, 0.33, miring + n * 0.05);
            batu = batu.max(gunung * halus(230.0, 400.0, h + n * 40.0) * 0.8).max(karst * halus(0.05, 0.22, miring + n * 0.03));
            let mut tanah = halus(4.4, 1.9, h + n * 1.3);
            let jalan = self.a.jarak_jalan(x, z);
            tanah = tanah.max(halus(4.6, 2.0, jalan + n * 1.5) * (1.0 - sungai) * 0.95);
            tanah = tanah.max(halus(40.0, 28.0, Arunika::jarak_desa(x, z) + n * 4.0) * 0.85);
            let sawah = halus(0.35, 0.65, sawah) * (1.0 - tanah);
            let hutan = if h < 5.0 { 0.0 } else { lebat(&self.a, x, z) * (1.0 - sawah) * halus(5.0, 9.0, h) * halus(150.0, 190.0, Arunika::jarak_desa(x, z)) };
            self.bahan[q] = u8n(batu * (1.0 - sawah * 0.85));
            self.bahan[q + 1] = u8n(tanah);
            self.bahan[q + 2] = u8n(hutan);
            self.bahan[q + 3] = u8n(sawah);
        }
    }

    /// Tanah ditambah tajuk pohon dan atap, supaya semuanya ikut membayangi.
    fn siapkan_penghalang(&mut self) {
        let w = N + 1;
        let mut p: Vec<f32> = (0..N * N)
            .map(|k| {
                let (i, j) = (k % N, k / N);
                let t = &self.tinggi;
                ((t[j * w + i] + t[j * w + i + 1] + t[(j + 1) * w + i] + t[(j + 1) * w + i + 1]) * 0.25).max(0.0)
            })
            .collect();
        self.tanah = p.clone();
        let mut tonjol = |x: f32, z: f32, atas: f32, jari: f32| {
            let (u, v, r) = ((x + PARUH) / SEL - 0.5, (z + PARUH) / SEL - 0.5, jari / SEL);
            let (i0, i1) = ((u - r).ceil().max(0.0) as usize, ((u + r).floor().max(0.0) as usize).min(N - 1));
            let (j0, j1) = ((v - r).ceil().max(0.0) as usize, ((v + r).floor().max(0.0) as usize).min(N - 1));
            for j in j0..=j1 {
                for i in i0..=i1 {
                    if (i as f32 - u).hypot(j as f32 - v) <= r {
                        p[j * N + i] = p[j * N + i].max(atas);
                    }
                }
            }
        };
        for q in &self.pohon {
            let (t, r) = q.jenis.tajuk();
            tonjol(q.x, q.z, q.y + t * q.skala, (r * q.skala).max(SEL * 0.55));
        }
        for q in &self.rumah {
            let [lx, lz, t] = q.jenis.ukuran();
            tonjol(q.x, q.z, q.y + t * 0.8 * q.skala, (lx + lz) * 0.5 * q.skala);
        }
        self.penghalang = p;
    }

    /// Satu posisi matahari: sapu tinggi bayangan dari sisi matahari ke sisi seberangnya.
    fn sapu_surya(&mut self, k: usize) {
        let sore = k >= SURYA;
        let q = k % SURYA;
        // pagi berjalan terbit -> siang; sore berjalan terbenam -> siang, jadi rumusnya sama
        let porsi = |q: usize| (q as f32 + 0.35) / SURYA as f32;
        let jam = if sore { 0.75 - 0.25 * porsi(q) } else { 0.25 + 0.25 * porsi(q) };
        if q == 0 {
            self.lalu.fill(1.0);
            self.saat.fill(2.0);
        }
        let s = arah_matahari(jam);
        let mendatar = s.x.hypot(s.z).max(1e-4);
        let (ux, uz) = (s.x / mendatar, s.z / mendatar);
        // maju satu sel di sumbu utama; data disusun supaya sumbu lainnya berurutan di memori
        let utama_x = ux.abs() > uz.abs();
        if utama_x != self.melintang {
            for v in [&mut self.lalu, &mut self.saat, &mut self.penghalang, &mut self.tanah] {
                *v = balik(v);
            }
            self.melintang = utama_x;
        }
        let (maju, geser) = if utama_x { (ux, uz / ux.abs()) } else { (uz, ux / uz.abs()) };
        let turun = s.y / mendatar * SEL * (1.0 + geser * geser).sqrt();
        let lompat = geser.floor();
        let (o, u) = ((lompat as i32 + PAD as i32) as usize, geser - lompat);
        let (sebelum, awal) = (if q == 0 { 0.0 } else { porsi(q - 1) }, porsi(q));
        let mut dulu = vec![-1e6f32; N + 2 * PAD];
        let mut kini = dulu.clone();
        for t in 0..N {
            let a = if maju > 0.0 { N - 1 - t } else { t };
            let r = a * N..(a + 1) * N;
            let (tanah, halang) = (&self.tanah[r.clone()], &self.penghalang[r.clone()]);
            let (lalu, saat) = (&mut self.lalu[r.clone()], &mut self.saat[r]);
            let (d0, d1) = (&dulu[o..o + N], &dulu[o + 1..o + 1 + N]);
            let isi = &mut kini[PAD..PAD + N];
            for b in 0..N {
                let masuk = d0[b] * (1.0 - u) + d1[b] * u - turun;
                isi[b] = masuk.max(halang[b]);
                // positif berarti masih terbayang
                let selisih = (masuk - tanah[b] - 0.4).clamp(-40.0, 40.0);
                let d = lalu[b].max(1e-3);
                let mulai = sebelum + (awal - sebelum) * d / (d - selisih.min(0.0));
                let baru_terang = lalu[b] > 0.0 && selisih <= 0.0;
                saat[b] = if selisih > 0.0 { 2.0 } else if baru_terang { mulai } else { saat[b] };
                lalu[b] = selisih;
            }
            std::mem::swap(&mut dulu, &mut kini);
        }
        if q == SURYA - 1 {
            let jadi = if self.melintang { balik(&self.saat) } else { self.saat.clone() };
            for n in 0..N * N {
                self.surya[n * 2 + usize::from(sore)] = u8n(jadi[n]);
            }
        }
    }
}

/// Tukar baris dan kolom, per kotak kecil supaya ramah singgahan memori.
fn balik(v: &[f32]) -> Vec<f32> {
    const K: usize = 32;
    let mut h = vec![0.0; N * N];
    for bj in (0..N).step_by(K) {
        for bi in (0..N).step_by(K) {
            for j in bj..bj + K {
                for i in bi..bi + K {
                    h[i * N + j] = v[j * N + i];
                }
            }
        }
    }
    h
}

fn u8n(v: f32) -> u8 {
    (jepit(v, 0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Rata-rata kotak dua arah pada kisi (N+1)².
fn kabur(h: &[f32], r: usize) -> Vec<f32> {
    let w = N + 1;
    let satu = |src: &[f32], dst: &mut [f32], maju: usize, baris: usize| {
        for b in 0..w {
            let at = |i: usize| src[b * baris + i.min(w - 1) * maju];
            let mut s: f32 = (0..=r).map(&at).sum::<f32>() + at(0) * r as f32;
            for i in 0..w {
                dst[b * baris + i * maju] = s / (2 * r + 1) as f32;
                s += at(i + r + 1) - at(i.saturating_sub(r));
            }
        }
    };
    let mut a = vec![0.0; w * w];
    let mut b = vec![0.0; w * w];
    satu(h, &mut a, 1, w);
    satu(&a, &mut b, w, 1);
    b
}
