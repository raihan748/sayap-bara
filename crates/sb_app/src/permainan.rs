use glam::{Mat4, Vec3};
use glow::HasContext;
use sb_dunia::{Kemajuan, Pembangun, Pulau};
use sb_gambar::{Adegan, Gl, Mutu, Pelukis};
use sb_kontrak::{KeadaanNaga, Masukan, SifatNaga};
use sb_sim::{Kamera, Penerbang};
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
    pub daya: f32,
    waktu: f32,
    lalu: f64,
    diam: bool,
}

fn detik() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now())
}

impl Permainan {
    pub fn baru() -> Result<Self, JsValue> {
        let kanvas: web_sys::HtmlCanvasElement =
            web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("kanvas")).ok_or("kanvas tidak ada")?.dyn_into()?;
        let pilihan = js_sys::Object::new();
        for (k, v) in [("antialias", false), ("alpha", false), ("depth", false), ("stencil", false)] {
            js_sys::Reflect::set(&pilihan, &k.into(), &v.into())?;
        }
        js_sys::Reflect::set(&pilihan, &"powerPreference".into(), &"high-performance".into())?;
        let konteks: web_sys::WebGl2RenderingContext = kanvas.get_context_with_context_options("webgl2", &pilihan)?.ok_or("WebGL2 tidak ada")?.dyn_into()?;
        let gl: Gl = Rc::new(glow::Context::from_webgl2_context(konteks.clone()));
        let pelukis = Pelukis::baru(gl.clone(), Mutu::Sedang)?;
        Ok(Self {
            kanvas,
            gl,
            konteks,
            pelukis,
            tahap: Tahap::Bangun(Box::new(Pembangun::baru(7341))),
            naga: Penerbang::baru(SifatNaga::BARA),
            kamera: Kamera::default(),
            jam: 0.33,
            daya: 0.0,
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

    fn bangun(&mut self) -> Result<(), String> {
        let t = detik();
        while let Tahap::Bangun(b) = &mut self.tahap {
            if b.langkah() == Kemajuan::Selesai {
                let Tahap::Bangun(b) = std::mem::replace(&mut self.tahap, Tahap::Bangun(Box::new(Pembangun::baru(0)))) else { return Ok(()) };
                let p = b.jadi();
                self.pelukis.siapkan_pulau(&p)?;
                self.tahap = Tahap::Main(Box::new(p));
                self.pindah("desa");
            } else if detik() - t > 30.0 {
                break;
            }
        }
        Ok(())
    }

    /// Letakkan naga di awal sebuah adegan.
    fn pindah(&mut self, adegan: &str) {
        let (pos, hadap) = match adegan {
            "judul" => (Vec3::new(-420.0, 60.0, 1500.0), 2.4),
            "sungai" => (Vec3::new(330.0, 14.0, 200.0), 3.1),
            "puncak" => (Vec3::new(330.0, 520.0, -420.0), -2.3),
            _ => (Vec3::new(95.0, 78.0, 850.0), std::f32::consts::PI),
        };
        self.naga.taruh(pos, hadap);
        self.kamera.lompat(hadap);
        self.pelukis.segarkan();
    }

    pub fn bingkai(&mut self, t: f64) -> bool {
        let dt = ((t - self.lalu) / 1000.0).clamp(0.0, 0.05) as f32;
        self.lalu = t;
        let hasil = self.bangun().and_then(|_| {
            if self.diam {
                return Ok(());
            }
            let r = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio());
            let (w, h) = ((self.kanvas.client_width() as f64 * r) as u32, (self.kanvas.client_height() as f64 * r) as u32);
            self.langkah(dt);
            self.lukis(w, h, dt)
        });
        if let Err(e) = hasil {
            web_sys::console::error_1(&e.into());
            return false;
        }
        true
    }

    fn langkah(&mut self, dt: f32) {
        let Tahap::Main(p) = &self.tahap else { return };
        self.waktu += dt;
        let i = Masukan::default();
        self.naga.langkah(dt, &i, &**p, &mut vec![]);
        self.kamera.langkah(dt, &self.naga, &i, &**p, self.pelukis.aspek());
    }

    fn lukis(&mut self, w: u32, h: u32, dt: f32) -> Result<(), String> {
        if (self.kanvas.width(), self.kanvas.height()) != (w, h) {
            self.kanvas.set_width(w);
            self.kanvas.set_height(h);
        }
        self.pelukis.ukuran(w, h, 1.0)?;
        if matches!(self.tahap, Tahap::Main(_)) {
            let lihat: Mat4 = self.kamera.lihat();
            let n = &self.naga;
            let naga = KeadaanNaga { pos: n.pos, putaran: n.putaran(), kecepatan: n.kecepatan, pose: n.pose(), daya: self.daya };
            self.pelukis.gambar(&Adegan { waktu: self.waktu, dt, jam: self.jam, lihat, kam: self.kamera.pos, fov: self.kamera.fov, laju: n.laju, sapu: n.sapu, naga: Some(&naga) });
        }
        Ok(())
    }

    pub fn lewati(&mut self, bagian: u32) {
        self.pelukis.lewati = bagian;
    }

    pub fn potret(&mut self, adegan: &str, jam: f32) -> Result<(), String> {
        while matches!(self.tahap, Tahap::Bangun(_)) {
            self.bangun()?;
        }
        self.diam = true;
        self.jam = jam;
        self.pindah(adegan);
        self.langkah(1.0 / 60.0);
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
            self.langkah(1.0 / 60.0);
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
