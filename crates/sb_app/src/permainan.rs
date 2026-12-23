use crate::dengar;
use crate::irama::{Irama, Saran};
use crate::kendali::{Aksi, Kendali};
use crate::papan::{self, Layar, Papan};
use crate::pemandu::{Pemandu, Tanda};
use glam::{Mat4, Vec3};
use glow::HasContext;
use sb_dunia::{Kemajuan, Pembangun, Pulau};
use sb_gambar::{Adegan, Gl, Mutu, Pelukis};
use sb_kontrak::hitung::{halus, redam};
use sb_kontrak::{AlasanDarat, KeadaanNaga, Kejadian, Masukan, SifatNaga};
use sb_sim::{Kamera, Keadaan, Penerbang};
use std::rc::Rc;
use wasm_bindgen::{JsCast, JsValue};

enum Tahap {
    Bangun(Box<Pembangun>),
    Main(Box<Pulau>),
}

pub struct Permainan {
    kanvas: web_sys::HtmlCanvasElement,
    gl: Gl,
    konteks: web_sys::WebGl2RenderingContext,
    pelukis: Pelukis,
    tahap: Tahap,
    naga: Penerbang,
    kamera: Kamera,
    jam: f32,
    daya: f32,
    /// Dipaksa dari luar untuk potret uji.
    pub daya_uji: Option<f32>,
    pub lengkap: bool,
    layar: Layar,
    papan: Papan,
    pemandu: Pemandu,
    irama: Irama,
    kejadian: Vec<Kejadian>,
    /// Mutu dipilih lewat alamat halaman, jadi tidak diubah otomatis.
    mutu_tetap: bool,
    ukuran_css: (i32, i32),
    adegan: String,
    waktu: f32,
    lalu: f64,
    diam: bool,
}

fn detik() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now())
}

impl Permainan {
    pub fn baru() -> Result<Self, JsValue> {
        let w = web_sys::window().ok_or("bukan di browser")?;
        let d = w.document().ok_or("tidak ada halaman")?;
        let kanvas: web_sys::HtmlCanvasElement = d.get_element_by_id("kanvas").ok_or("kanvas tidak ada")?.dyn_into()?;
        let cari = web_sys::UrlSearchParams::new_with_str(&w.location().search()?)?;
        let mutu = cari.get("mutu").and_then(|m| m.parse().ok());
        let pilihan = js_sys::Object::new();
        for (k, v) in [("antialias", false), ("alpha", false), ("depth", false), ("stencil", false)] {
            js_sys::Reflect::set(&pilihan, &k.into(), &v.into())?;
        }
        js_sys::Reflect::set(&pilihan, &"powerPreference".into(), &"high-performance".into())?;
        let konteks: web_sys::WebGl2RenderingContext = kanvas.get_context_with_context_options("webgl2", &pilihan)?.ok_or("WebGL2 tidak ada")?.dyn_into()?;
        let gl: Gl = Rc::new(glow::Context::from_webgl2_context(konteks.clone()));
        let pelukis = Pelukis::baru(gl.clone(), Mutu::dari(mutu.unwrap_or(2)))?;
        dengar::pasang(&w, &kanvas)?;
        Ok(Self {
            kanvas,
            gl,
            konteks,
            pelukis,
            tahap: Tahap::Bangun(Box::new(Pembangun::baru(7341))),
            naga: Penerbang::baru(SifatNaga::BARA),
            kamera: Kamera::default(),
            jam: cari.get("jam").and_then(|j| j.parse().ok()).filter(|j: &f32| j.is_finite()).unwrap_or(0.33).rem_euclid(1.0),
            daya: 0.0,
            daya_uji: None,
            lengkap: false,
            layar: Layar::Muat,
            papan: Papan::baru(&d)?,
            pemandu: Pemandu::default(),
            irama: Irama::default(),
            kejadian: vec![],
            mutu_tetap: mutu.is_some(),
            ukuran_css: (0, 0),
            adegan: cari.get("adegan").unwrap_or_else(|| "desa".into()),
            waktu: 0.0,
            lalu: 0.0,
            diam: false,
        })
    }

    pub fn pasang_model(&mut self, nama: &str, isi: &[u8]) -> Result<(), String> {
        self.pelukis.pasang_model(nama, isi)
    }

    pub fn pasang_gambar(&mut self, nama: &str, gambar: &web_sys::ImageBitmap) -> Result<(), String> {
        let k = &self.konteks;
        self.pelukis.pasang_gambar(nama, || {
            k.tex_image_2d_with_u32_and_u32_and_image_bitmap(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, glow::RGBA, glow::UNSIGNED_BYTE, gambar).map_err(|_| format!("gambar {nama} ditolak GPU"))
        })
    }

    /// Satu potong kerja menyusun pulau, sekitar 25 ms. Benar bila sudah jadi.
    pub fn susun(&mut self) -> Result<bool, String> {
        let t = detik();
        while let Tahap::Bangun(b) = &mut self.tahap {
            let k = b.langkah();
            if let Kemajuan::Jalan(k) = k {
                self.papan.bangun(k);
            } else {
                let Tahap::Bangun(b) = std::mem::replace(&mut self.tahap, Tahap::Bangun(Box::new(Pembangun::baru(0)))) else { return Ok(false) };
                let p = b.jadi();
                self.pelukis.siapkan_pulau(&p)?;
                self.tahap = Tahap::Main(Box::new(p));
                self.papan.bangun(1.0);
                self.pindah("judul");
                return Ok(true);
            }
            if detik() - t > 25.0 {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Letakkan naga di awal sebuah adegan.
    fn pindah(&mut self, adegan: &str) {
        let (pos, hadap) = match adegan {
            "judul" => (Vec3::new(250.0, 84.0, 930.0), -2.5),
            "sungai" => (Vec3::new(330.0, 14.0, 200.0), 3.1),
            "puncak" => (Vec3::new(330.0, 520.0, -420.0), -2.3),
            _ => (Vec3::new(95.0, 78.0, 850.0), std::f32::consts::PI),
        };
        self.naga.taruh(pos, hadap);
        self.kamera.lompat(hadap);
        self.pelukis.segarkan();
    }

    pub fn bingkai(&mut self, t: f64) -> bool {
        let selang = t - self.lalu;
        let dt = (selang / 1000.0).clamp(0.0, 0.05) as f32;
        self.lalu = t;
        let hasil = (|| {
            if self.diam {
                return Ok(());
            }
            if self.layar == Layar::Muat {
                if !self.lengkap || !matches!(self.tahap, Tahap::Main(_)) {
                    return Ok(());
                }
                self.ganti_layar(Layar::Judul);
            }
            let css = (self.kanvas.client_width(), self.kanvas.client_height());
            if css != self.ukuran_css {
                self.ukuran_css = css;
                let papan = &self.papan;
                dengar::dengan(|k| papan.letak(k, css.0 as f32, css.1 as f32));
            }
            if self.layar != Layar::Jeda {
                self.atur_irama(selang as f32);
            }
            let (w, h) = self.piksel(css);
            self.main_kan(dt);
            self.lukis(w, h, if self.layar == Layar::Jeda { 0.0 } else { dt })
        })();
        if let Err(e) = hasil {
            // halaman yang memberi tahu pemain, lihat web/mulai.js
            let rinci = web_sys::CustomEventInit::new();
            rinci.set_detail(&e.as_str().into());
            if let (Some(w), Ok(p)) = (web_sys::window(), web_sys::CustomEvent::new_with_event_init_dict("sb-gagal", &rinci)) {
                let _ = w.dispatch_event(&p);
            }
            return false;
        }
        true
    }

    fn langkah(&mut self, dt: f32, i: &Masukan) {
        let Tahap::Main(p) = &self.tahap else { return };
        self.waktu += dt;
        // satu hari di pulau berlangsung 24 menit
        if !self.diam {
            self.jam = (self.jam + dt / 1440.0).fract();
        }
        self.naga.hadap_kamera = self.kamera.hadap();
        self.naga.langkah(dt, i, &**p, &mut self.kejadian);
        self.kamera.langkah(dt, &self.naga, i, &**p, self.pelukis.aspek());
        // batik ikut membara saat melaju kencang
        self.daya = self.daya_uji.unwrap_or_else(|| redam(self.daya, halus(62.0, 118.0, self.naga.laju), 1.6, dt));
    }

    pub fn terbang(&mut self) {
        if self.layar == Layar::Judul {
            let a = self.adegan.clone();
            self.pindah(&a);
        }
        if matches!(self.layar, Layar::Judul | Layar::Jeda) {
            dengar::dengan(Kendali::bersihkan);
            self.ganti_layar(Layar::Terbang);
        }
    }

    fn ganti_layar(&mut self, l: Layar) {
        self.layar = l;
        self.papan.layar(l);
        // tombol sentuh baru punya ukuran sesudah layarnya tampil
        self.ukuran_css = (0, 0);
    }

    /// Ukuran gambar: setajam layar, tetapi dibatasi supaya layar rapat tidak membebani GPU.
    fn piksel(&self, (w, h): (i32, i32)) -> (u32, u32) {
        let r = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio()).clamp(0.5, 2.0);
        let batas = match self.pelukis.mutu {
            Mutu::Rendah => 1.0e6,
            Mutu::Sedang => 1.8e6,
            Mutu::Tinggi => 3.7e6,
        };
        let (w, h) = (w as f64 * r, h as f64 * r);
        let k = (batas / (w * h).max(1.0)).sqrt().min(1.0);
        (((w * k) as u32).max(16), ((h * k) as u32).max(16))
    }

    fn atur_irama(&mut self, selang: f32) {
        match self.irama.catat(selang) {
            Some(Saran::TurunkanMutu) if !self.mutu_tetap => self.pelukis.mutu = Mutu::Rendah,
            Some(Saran::Pulihkan(_)) if !self.mutu_tetap => self.pelukis.mutu = Mutu::Sedang,
            _ => {}
        }
    }

    fn main_kan(&mut self, dt: f32) {
        dengar::baca_gamepad(dt);
        let aksi = dengar::dengan(Kendali::aksi);
        if aksi.contains(&Aksi::Jeda) {
            match self.layar {
                Layar::Terbang => self.ganti_layar(Layar::Jeda),
                Layar::Judul | Layar::Jeda => return self.terbang(),
                Layar::Muat => {}
            }
        }
        match self.layar {
            Layar::Judul => {
                // terbang berputar pelan sambil kamera mengitari naga
                let i = Masukan { x: 0.16, y: 0.02, lihat_x: -dt * 0.11, ..Default::default() };
                self.langkah(dt, &i);
                self.kejadian.clear();
            }
            Layar::Terbang => {
                let di_tanah = self.naga.keadaan == Keadaan::DiTanah;
                let i = dengar::dengan(|k| k.ambil(dt, di_tanah));
                if let Tahap::Main(p) = &self.tahap {
                    for a in aksi {
                        match a {
                            Aksi::Darat => self.naga.alih_darat(&**p, &mut self.kejadian),
                            Aksi::Putar => self.naga.menghindar(if i.x.abs() > 0.2 { i.x } else { 0.0 }, &mut self.kejadian),
                            Aksi::Jeda => {}
                        }
                    }
                }
                self.langkah(dt, &i);
                self.pemandu.langkah(dt, Tanda { kemudi: i.x.abs().max(i.y.abs()) > 0.3, kepak: i.kepak, tukik: i.tukik, di_tanah: self.naga.keadaan == Keadaan::DiTanah });
                self.kabarkan();
            }
            _ => {}
        }
        let n = &self.naga;
        let (papan, pemandu) = (&mut self.papan, &self.pemandu);
        dengar::dengan(|k| {
            papan.perbarui(
                dt,
                k,
                &papan::Keadaan { laju: n.laju, tinggi: n.tinggi, tenaga: n.stamina / n.stamina_maks().max(1.0), lelah: n.lelah, di_tanah: n.keadaan == Keadaan::DiTanah, petunjuk: pemandu.pesan(k.alat) },
            );
        });
    }

    fn kabarkan(&mut self) {
        for k in self.kejadian.drain(..) {
            self.papan.warta(match k {
                Kejadian::Lelah => "Sayap lelah. Melayang atau menukik untuk memulihkan tenaga.",
                Kejadian::TidakBisaMendarat(AlasanDarat::Laut) => "Tidak bisa mendarat di laut. Cari daratan dulu.",
                Kejadian::TidakBisaMendarat(AlasanDarat::TerlaluTinggi) => "Terlalu tinggi untuk mendarat. Turun dulu.",
                Kejadian::TidakBisaMendarat(AlasanDarat::TerlaluMiring) => "Tanah di depan terlalu miring. Cari tempat datar.",
                Kejadian::TepiDunia => "Angin samudra mendorongmu kembali ke pulau.",
                _ => continue,
            });
        }
    }

    fn lukis(&mut self, w: u32, h: u32, dt: f32) -> Result<(), String> {
        if (self.kanvas.width(), self.kanvas.height()) != (w, h) {
            self.kanvas.set_width(w);
            self.kanvas.set_height(h);
        }
        self.pelukis.ukuran(w, h, if self.diam { 1.0 } else { self.irama.skala })?;
        if matches!(self.tahap, Tahap::Main(_)) {
            let lihat: Mat4 = self.kamera.lihat();
            let n = &self.naga;
            let naga = KeadaanNaga { pos: n.pos, putaran: n.putaran(), kecepatan: n.kecepatan, pose: n.pose(), daya: self.daya };
            self.pelukis.gambar(&Adegan { waktu: self.waktu, dt, jam: self.jam, lihat, kam: self.kamera.pos, fov: self.kamera.fov, laju: n.laju, sapu: n.sapu, naga: Some(&naga) });
        }
        Ok(())
    }

    pub fn maju(&mut self, bingkai: u32) -> String {
        for i in 0..bingkai {
            // gerak tubuh ikut maju hanya saat digambar, jadi detik terakhir digambar penuh
            let lukis = i + 75 >= bingkai;
            if lukis {
                let t = self.lalu + 1000.0 / 60.0;
                self.bingkai(t);
            } else {
                self.main_kan(1.0 / 60.0);
            }
        }
        let n = &self.naga;
        let keadaan = format!("{:?}", n.keadaan);
        format!(
            "{{\"x\":{:.0},\"y\":{:.0},\"z\":{:.0},\"hadap\":{:.2},\"laju\":{:.0},\"tinggi\":{:.0},\"tenaga\":{:.0},\"keadaan\":\"{keadaan}\",\"skala\":{},\"layar\":\"{:?}\"}}",
            n.pos.x, n.pos.y, n.pos.z, n.hadap, n.laju, n.tinggi, n.stamina, self.irama.skala, self.layar
        )
    }

    pub fn lewati(&mut self, bagian: u32) {
        self.pelukis.lewati = bagian;
    }

    pub fn potret(&mut self, adegan: &str, jam: f32) -> Result<(), String> {
        while matches!(self.tahap, Tahap::Bangun(_)) {
            self.susun()?;
        }
        self.diam = true;
        self.jam = jam;
        self.pindah(adegan);
        self.langkah(1.0 / 60.0, &Masukan::default());
        // "@x,y,z,x,y,z": kamera bebas di titik pertama, menatap titik kedua
        if let Some(a) = adegan.strip_prefix('@') {
            let v: Vec<f32> = a.split(',').filter_map(|s| s.trim().parse().ok()).collect();
            if let [a, b, c, d, e, f] = v[..] {
                self.kamera.pasang(Vec3::new(a, b, c), Vec3::new(d, e, f), 0.95);
            }
        }
        self.lukis(self.kanvas.width(), self.kanvas.height(), 1.0 / 60.0)
    }

    pub fn ukur(&mut self, adegan: &str, mutu: u32, w: u32, h: u32, banyak: u32) -> Result<String, String> {
        self.pelukis.mutu = Mutu::dari(mutu);
        self.kanvas.set_width(w);
        self.kanvas.set_height(h);
        self.potret(adegan, self.jam)?;
        let mut baca = [0u8; 4];
        let mut tunggu = || unsafe { self.gl.read_pixels(0, 0, 1, 1, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut baca))) };
        tunggu();
        let (mut cpu, mut total) = (vec![], vec![]);
        for _ in 0..banyak.clamp(3, 200) + 4 {
            let a = detik();
            self.langkah(1.0 / 60.0, &Masukan::default());
            self.lukis(w, h, 1.0 / 60.0)?;
            let b = detik();
            unsafe { self.gl.read_pixels(0, 0, 1, 1, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut baca))) };
            cpu.push(b - a);
            total.push(detik() - a);
        }
        // bingkai pertama masih mengisi singgahan GPU
        let tengah = |v: &mut Vec<f64>| {
            v.drain(..4);
            v.sort_by(f64::total_cmp);
            (v[v.len() / 2], v[v.len() - 1])
        };
        let ((c, _), (t, puncak)) = (tengah(&mut cpu), tengah(&mut total));
        let h = &self.pelukis.hitung;
        Ok(format!("{{\"cpu\":{c:.2},\"total\":{t:.2},\"puncak\":{puncak:.2},\"segitiga\":{},\"panggilan\":{}}}", h.segitiga.get(), h.panggilan.get()))
    }
}
