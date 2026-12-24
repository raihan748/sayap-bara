use crate::dengar;
use crate::irama::{Irama, mutu_sesudah};
use crate::kendali::{Aksi, Kendali};
use crate::laga::{Laga, Lingkup, MasukanLaga, Minta};
use crate::papan::{self, Layar, Papan};
use crate::pemandu::{Pemandu, Tanda};
use crate::pembuka::{Bidikan, Pembuka};
use glam::{Vec2, Vec3};
use glow::HasContext;
use sb_dunia::{Kemajuan, Pembangun, Pulau};
use sb_gambar::{Adegan, Gl, Mutu, Pelita, Pelukis};
use sb_kontrak::hitung::{campur, halus, redam};
use sb_kontrak::matahari::arah_matahari;
use sb_kontrak::isi::JenisTitik;
use sb_kontrak::ui::{AksiUi, HasilUi, LayarUi};
use sb_kontrak::{AlasanDarat, KeadaanMusik, KeadaanNaga, Kejadian, Masukan, Medan, Simpanan};
use sb_sim::{Cerita, Kamera, Keadaan, Penerbang};
use sb_suara::Suara;
use sb_ui::Ui;
use std::rc::Rc;
use wasm_bindgen::{JsCast, JsValue};

enum Tahap {
    Bangun(Box<Pembangun>),
    Main(Box<Pulau>),
}

/// Peralihan dari adegan pembuka ke tangan pemain.
struct Alih {
    /// Letak kamera dan titik tatap terakhir, relatif terhadap naga.
    dari: Bidikan,
    lama: f32,
    pelita: Pelita,
}
/// Kamera mengayun ke belakang naga selama ini.
const AYUN: f32 = 2.8;
/// Pelita pembuka padam satu per satu selama ini.
const PADAM: f32 = 40.0;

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
    /// Mutu di setelan yang terakhir diterapkan, 0 otomatis.
    mutu_pilihan: u8,
    ukuran_css: (i32, i32),
    /// Dipilih lewat alamat halaman; tanpa itu, permainan menyambung dari adegan pembuka.
    adegan: Option<String>,
    jam_tetap: bool,
    pembuka: Pembuka,
    alih: Option<Alih>,
    waktu: f32,
    lalu: f64,
    diam: bool,
    /// Kamera jurus dinaikkan sekian meter supaya bukit tidak menutupi adegan.
    angkat: f32,
    laga: Laga,
    suara: Suara,
    ui: Ui,
    menu: LayarUi,
    /// Menunggu percakapan selesai sebelum ditampilkan.
    hasil: Option<HasilUi>,
    /// Pemain sudah memegang kendali; layar muat berikutnya kembali ke permainan, bukan ke judul.
    sudah_main: bool,
    /// Pulau selesai dibangun, cerita belum diberi tahu.
    baru_tiba: bool,
    sisa_simpan: f32,
    /// Tubuh naga yang sudah diminta ke halaman.
    diminta: Vec<&'static str>,
    vp: glam::Mat4,
}

const KUNCI: &str = "sayap-bara";
/// Simpan otomatis tiap sekian detik.
const JEDA_SIMPAN: f32 = 15.0;

fn gudang() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// Simpanan yang tidak terbaca disisihkan, bukan ditimpa, supaya masih bisa diselamatkan.
fn buka_simpanan() -> Simpanan {
    let Some(teks) = gudang().and_then(|g| g.get_item(KUNCI).ok()?) else { return Simpanan::default() };
    Cerita::muat(&teks).unwrap_or_else(|_| {
        if let Some(g) = gudang() {
            let _ = g.set_item("sayap-bara-rusak", &teks);
        }
        Simpanan::default()
    })
}

/// Detik sejak 1970 dan nomor hari menurut jam setempat.
fn jam_dinding() -> (f64, u32) {
    let ms = js_sys::Date::now();
    let geser = js_sys::Date::new_0().get_timezone_offset() * 60_000.0;
    (ms / 1000.0, ((ms - geser) / 86_400_000.0).max(0.0) as u32)
}

fn kirim_peristiwa(nama: &str, rinci: &str) {
    let isi = web_sys::CustomEventInit::new();
    isi.set_detail(&rinci.into());
    if let (Some(w), Ok(p)) = (web_sys::window(), web_sys::CustomEvent::new_with_event_init_dict(nama, &isi)) {
        let _ = w.dispatch_event(&p);
    }
}

fn detik() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now())
}

/// Berapa meter mata harus naik supaya garis pandang ke `tatap` bebas dari tanah.
fn terhalang(p: &impl Medan, mata: Vec3, tatap: Vec3) -> f32 {
    let mut perlu = 0.0f32;
    for i in 3..=16 {
        let t = i as f32 / 16.0;
        let q = tatap.lerp(mata, t);
        perlu = perlu.max((p.lantai(q.x, q.z, q.y).tinggi + 4.0 - q.y) / t);
    }
    perlu.min(260.0)
}

impl Permainan {
    pub fn baru() -> Result<Self, JsValue> {
        let w = web_sys::window().ok_or("bukan di browser")?;
        let d = w.document().ok_or("tidak ada halaman")?;
        let kanvas: web_sys::HtmlCanvasElement = d.get_element_by_id("kanvas").ok_or("kanvas tidak ada")?.dyn_into()?;
        let cari = web_sys::UrlSearchParams::new_with_str(&w.location().search()?)?;
        let mutu = cari.get("mutu").and_then(|m| m.parse().ok());
        let jam = cari.get("jam").and_then(|j| j.parse().ok()).filter(|j: &f32| j.is_finite());
        let pilihan = js_sys::Object::new();
        for (k, v) in [("antialias", false), ("alpha", false), ("depth", false), ("stencil", false)] {
            js_sys::Reflect::set(&pilihan, &k.into(), &v.into())?;
        }
        js_sys::Reflect::set(&pilihan, &"powerPreference".into(), &"high-performance".into())?;
        let konteks: web_sys::WebGl2RenderingContext = kanvas.get_context_with_context_options("webgl2", &pilihan)?.ok_or("WebGL2 tidak ada")?.dyn_into()?;
        let gl: Gl = Rc::new(glow::Context::from_webgl2_context(konteks.clone()));
        let pelukis = Pelukis::baru(gl.clone(), Mutu::dari(mutu.unwrap_or(2)))?;
        dengar::pasang(&w, &kanvas)?;
        // tombol di papan tempur harus sudah ada sebelum `Papan` mencarinya
        let ui = Ui::baru(&d)?;
        let laga = Laga::baru(buka_simpanan());
        let mut jadi = Self {
            kanvas,
            gl,
            konteks,
            pelukis,
            tahap: Tahap::Bangun(Box::new(Pembangun::baru(7341))),
            naga: Penerbang::baru(sb_isi::naga(0).sifat),
            kamera: Kamera::default(),
            jam: jam.unwrap_or(0.33).rem_euclid(1.0),
            daya: 0.0,
            daya_uji: None,
            lengkap: false,
            layar: Layar::Muat,
            papan: Papan::baru(&d)?,
            pemandu: Pemandu::default(),
            irama: Irama::default(),
            kejadian: vec![],
            mutu_tetap: mutu.is_some(),
            mutu_pilihan: 0,
            ukuran_css: (0, 0),
            adegan: cari.get("adegan"),
            jam_tetap: jam.is_some(),
            pembuka: Pembuka::default(),
            alih: None,
            waktu: 0.0,
            lalu: 0.0,
            diam: false,
            angkat: 0.0,
            laga,
            suara: Suara::default(),
            ui,
            menu: LayarUi::Tidak,
            hasil: None,
            sudah_main: false,
            baru_tiba: false,
            sisa_simpan: JEDA_SIMPAN,
            diminta: vec!["bara"],
            vp: glam::Mat4::IDENTITY,
        };
        jadi.terapkan_setelan();
        Ok(jadi)
    }

    fn terapkan_setelan(&mut self) {
        let s = self.laga.simpan().setelan;
        self.suara.keras(s.musik, s.bunyi);
        self.kamera.guncangan = if s.kurangi_guncang { 0.0 } else { 1.0 };
        if !self.mutu_tetap && s.mutu != self.mutu_pilihan {
            // kembali ke otomatis: mulai lagi dari tengah dan biarkan kelancaran yang menentukan
            self.pelukis.mutu = if s.mutu > 0 { Mutu::dari(s.mutu as u32) } else { Mutu::Sedang };
            self.irama = Irama::default();
        }
        self.mutu_pilihan = s.mutu;
        self.papan.setelan(&s);
    }

    pub fn simpan(&mut self) {
        self.sisa_simpan = JEDA_SIMPAN;
        if self.sudah_main && let Some(g) = gudang() {
            let _ = g.set_item(KUNCI, &self.laga.cerita.tulis());
        }
    }

    fn nomor_pulau(&self) -> u8 {
        if let Tahap::Main(p) = &self.tahap { p.nomor } else { 0 }
    }

    fn pindah_pulau(&mut self, n: u8) {
        self.simpan();
        self.menu = LayarUi::Tidak;
        self.tahap = Tahap::Bangun(Box::new(Pembangun::untuk(n)));
        self.alih = None;
        self.papan.bangun(0.0);
        self.papan.kabar(&format!("Terbang menuju {}", sb_isi::pulau(n).nama));
        self.ganti_layar(Layar::Muat);
    }

    /// Jalankan sesuatu pada `laga` dengan keadaan dunia sekarang.
    fn dengan_laga(&mut self, f: impl FnOnce(&mut Laga, &Lingkup)) {
        let Tahap::Main(p) = &self.tahap else { return };
        let (detik_dinding, hari) = jam_dinding();
        let h = self.kamera.lihat().inverse();
        f(&mut self.laga, &Lingkup { naga: &self.naga, bidik: -h.z_axis.truncate(), medan: &**p, pulau: p.nomor, detik_dinding, hari });
    }

    fn turuti(&mut self) {
        for m in self.laga.minta() {
            match m {
                Minta::PindahPulau(n) => return self.pindah_pulau(n),
                Minta::Letakkan { pos, hadap } => {
                    self.naga.taruh(pos, hadap);
                    self.kamera.lompat(hadap);
                }
                Minta::GantiSifat => {
                    self.naga.ganti_sifat(self.laga.sifat());
                    // potret formasi bisa bertambah: baca ulang letak tombol
                    self.ukuran_css = (0, 0);
                }
                Minta::Warta(t) => self.papan.warta(&t),
                Minta::Hasil(h) => self.hasil = Some(h),
                Minta::AturJam(j) => self.jam = j.rem_euclid(1.0),
                Minta::Simpan => self.simpan(),
            }
        }
        // halaman mengunduh tubuh naga baru saat pertama kali diperlukan
        let bos = sb_isi::BOS.get(self.nomor_pulau() as usize).and_then(|b| if let sb_kontrak::isi::WujudBos::Sosok(s) = b.wujud { sb_kontrak::tampil::Sosok::NAMA.get(s as usize).copied() } else { None });
        // Arcapada punya dua bos: Raka memakai tubuh naga, sesudahnya Sang Gerhana
        let bos = bos.or((self.nomor_pulau() == 6).then_some("gerhana"));
        // musuh pulau ini diunduh sejak awal, supaya sudah siap saat gelombang pertama datang
        let musuh = sb_isi::pulau(self.nomor_pulau()).musuh.iter().filter_map(|j| sb_kontrak::tampil::Sosok::NAMA.get(j.sosok() as usize).copied());
        let perlu = self.laga.simpan().formasi.iter().flatten().copied().chain(self.laga.keluar.naga.iter().map(|n| n.id));
        for n in perlu.map(|id| sb_isi::naga(id).tubuh.model()).chain(self.pelukis.tokoh_perlu()).chain(bos).chain(musuh).collect::<Vec<_>>() {
            if !self.diminta.contains(&n) {
                self.diminta.push(n);
                kirim_peristiwa("sb-model", n);
            }
        }
    }

    fn buka_menu(&mut self, l: LayarUi) {
        self.menu = l;
        dengar::dengan(Kendali::bersihkan);
        self.segarkan_menu();
    }

    fn segarkan_menu(&mut self) {
        let buka = self.menu != LayarUi::Tidak;
        dengar::dengan(|k| k.di_menu = buka);
        let misi = self.laga.cerita.misi_jalan();
        self.ui.tampilkan(&self.menu, self.laga.simpan(), misi, jam_dinding().0);
    }

    fn turuti_menu(&mut self) {
        let semua = self.ui.ambil();
        if semua.is_empty() {
            return;
        }
        for a in semua {
            match a {
                AksiUi::Buka(LayarUi::ApiUnggun(_)) => self.menu = LayarUi::ApiUnggun(self.laga.cerita.hampir()),
                AksiUi::Buka(l) => self.menu = l,
                AksiUi::Tutup => self.menu = LayarUi::Tidak,
                AksiUi::Ekspor => kirim_peristiwa("sb-ekspor", &self.laga.cerita.tulis()),
                AksiUi::Impor(t) => match Cerita::muat(&t) {
                    Ok(s) => return self.mulai_ulang(s),
                    Err(_) => self.papan.warta("Simpanan itu tidak terbaca. Salin ulang seluruh teksnya."),
                },
                AksiUi::Hapus => return self.mulai_ulang(Simpanan::default()),
                a => {
                    if let AksiUi::Atur(s) = a {
                        self.laga.cerita.simpan.setelan = s;
                        self.terapkan_setelan();
                    }
                    self.dengan_laga(|g, l| g.aksi(&a, l));
                    if matches!(a, AksiUi::MulaiMisi(_) | AksiUi::UlangiMisi | AksiUi::MulaiMenara | AksiUi::MulaiGerhana) {
                        // langsung terbang, tidak perlu menutup menu dulu
                        self.menu = LayarUi::Tidak;
                    }
                    self.turuti();
                }
            }
        }
        dengar::dengan(Kendali::bersihkan);
        self.segarkan_menu();
        self.simpan();
    }

    fn mulai_ulang(&mut self, s: Simpanan) {
        let n = s.pulau;
        self.laga = Laga::baru(s);
        self.hasil = None;
        self.terapkan_setelan();
        self.pindah_pulau(n);
        self.segarkan_menu();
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
                self.pindah("desa");
                self.baru_tiba = true;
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
            "sungai" => (Vec3::new(330.0, 14.0, 200.0), 3.1),
            "puncak" => (Vec3::new(330.0, 520.0, -420.0), -2.3),
            _ => match &self.tahap {
                Tahap::Main(p) if p.nomor > 0 => {
                    let d = p.cari(JenisTitik::Desa, 0).map_or(Vec3::ZERO, |t| t.pos);
                    let (lx, lz) = sb_dunia::arah_datang(p.nomor, (d.x, d.z));
                    let luar = Vec3::new(lx, 0.0, lz);
                    let pos = d + luar * 260.0;
                    (Vec3::new(pos.x, p.lantai(pos.x, pos.z, 900.0).tinggi.max(d.y) + 85.0, pos.z), (-luar.x).atan2(-luar.z))
                }
                _ => (Vec3::new(95.0, 78.0, 850.0), std::f32::consts::PI),
            },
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
                if self.lengkap && matches!(self.tahap, Tahap::Bangun(_)) {
                    self.susun()?;
                }
                if !self.lengkap || !matches!(self.tahap, Tahap::Main(_)) {
                    return Ok(());
                }
                self.ganti_layar(if self.sudah_main { Layar::Terbang } else { Layar::Judul });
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
            self.bunyikan(dt);
            if self.layar == Layar::Muat {
                return Ok(());
            }
            let henti = self.layar == Layar::Jeda || self.menu != LayarUi::Tidak;
            self.lukis(w, h, if henti { 0.0 } else { dt * self.laga.laju_waktu() })
        })();
        if let Err(e) = hasil {
            // halaman yang memberi tahu pemain, lihat web/mulai.js
            kirim_peristiwa("sb-gagal", &e);
            return false;
        }
        true
    }

    fn langkah(&mut self, dt: f32, i: &Masukan) {
        let Tahap::Main(p) = &self.tahap else { return };
        self.waktu += dt;
        // satu hari di pulau berlangsung sekitar setengah jam; fajar dan senja sengaja lebih lambat
        if !self.diam {
            let remang = halus(0.62, 0.20, arah_matahari(self.jam).y.abs());
            self.jam = (self.jam + dt / 1440.0 * (1.0 - 0.58 * remang)).fract();
        }
        if let Some(a) = &mut self.alih {
            a.lama += dt;
            if a.lama > PADAM {
                self.alih = None;
            }
        }
        self.naga.hadap_kamera = self.kamera.hadap();
        self.naga.langkah(dt, i, &**p, &mut self.kejadian);
        self.kamera.langkah(dt, &self.naga, i, &**p, self.pelukis.aspek());
        // batik ikut membara saat melaju kencang
        let meter = self.laga.tempur.meter(self.laga.tempur.aktif()) / 100.0;
        let mau = if self.laga.sedang_ulti() { 1.0 } else { halus(62.0, 118.0, self.naga.laju).max(meter * meter * 0.7) };
        self.daya = self.daya_uji.unwrap_or_else(|| redam(self.daya, mau, 1.6, dt));
    }

    pub fn terbang(&mut self) {
        // dipanggil dari dalam ketukan pemain, satu-satunya saat browser mengizinkan suara dinyalakan
        let _ = self.suara.hidupkan();
        if self.layar == Layar::Judul {
            match self.adegan.clone() {
                Some(a) => self.pindah(&a),
                None => {
                    // layar judul pergi sekarang juga, kendali menyusul begitu Bara tampil
                    self.pembuka.minta();
                    self.papan.layar(Layar::Terbang);
                    return;
                }
            }
        }
        if matches!(self.layar, Layar::Judul | Layar::Jeda) {
            dengar::dengan(Kendali::bersihkan);
            self.sudah_main = true;
            self.ganti_layar(Layar::Terbang);
        }
    }

    /// Serahkan Bara dari adegan pembuka ke pemain, di tempat dan saat yang sama.
    fn sambung(&mut self) {
        let (n, b) = (self.pembuka.naga(), self.pembuka.bidikan());
        self.naga.taruh(n.pos, self.pembuka.hadap);
        self.naga.laju = 26.0;
        self.naga.kecepatan = self.naga.depan * 26.0;
        self.kamera.lompat(self.pembuka.hadap);
        self.daya = n.daya;
        self.alih = Some(Alih { dari: Bidikan { kam: b.kam - n.pos, tatap: b.tatap - n.pos, fov: b.fov }, lama: 0.0, pelita: self.pembuka.pelita() });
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
        let saran = self.irama.catat(selang);
        if !self.mutu_tetap {
            self.pelukis.mutu = mutu_sesudah(self.pelukis.mutu, self.laga.simpan().setelan.mutu, saran);
        }
    }

    fn main_kan(&mut self, dt: f32) {
        dengar::baca_gamepad(dt);
        let aksi = dengar::dengan(Kendali::aksi);
        if aksi.contains(&Aksi::Jeda) {
            match self.layar {
                Layar::Terbang if self.menu != LayarUi::Tidak => self.buka_menu(LayarUi::Tidak),
                Layar::Terbang => {
                    self.simpan();
                    self.ganti_layar(Layar::Jeda);
                }
                Layar::Judul | Layar::Jeda => return self.terbang(),
                Layar::Muat => {}
            }
        }
        match self.layar {
            Layar::Judul => {
                if let Tahap::Main(p) = &self.tahap {
                    self.waktu += dt;
                    self.pembuka.langkah(dt, &**p, self.pelukis.aspek());
                    if !self.jam_tetap {
                        self.jam = self.pembuka.jam();
                    }
                }
                if self.pembuka.siap_diserahkan() {
                    self.sambung();
                    self.sudah_main = true;
                    dengar::dengan(Kendali::bersihkan);
                    self.ganti_layar(Layar::Terbang);
                }
            }
            Layar::Terbang => {
                if self.baru_tiba {
                    self.baru_tiba = false;
                    let mau = self.laga.simpan().pulau;
                    if mau != self.nomor_pulau() && self.adegan.is_none() {
                        return self.pindah_pulau(mau);
                    }
                    self.naga.ganti_sifat(self.laga.sifat());
                    self.dengan_laga(Laga::masuk);
                    if let Some(p) = sb_isi::PULAU.get(self.nomor_pulau() as usize) {
                        self.papan.warta(&format!("{}. {}", p.nama, p.adat));
                    }
                    self.turuti();
                }
                if aksi.contains(&Aksi::Menu) {
                    self.buka_menu(if self.menu == LayarUi::Tidak { LayarUi::Peta } else { LayarUi::Tidak });
                }
                self.turuti_menu();
                if self.menu != LayarUi::Tidak || self.layar != Layar::Terbang {
                    return;
                }
                let di_tanah = self.naga.keadaan == Keadaan::DiTanah;
                let (mut i, ulti) = dengar::dengan(|k| (k.ambil(dt, di_tanah), k.ulti()));
                let mut laga = MasukanLaga { sembur: i.sembur, keahlian: aksi.contains(&Aksi::Keahlian), ganti: None, ulti, kemudi: Vec2::new(i.x, i.y) };
                i.x *= self.laga.porsi_kemudi();
                i.y *= self.laga.porsi_kemudi();
                if let Tahap::Main(p) = &self.tahap {
                    for a in aksi {
                        match a {
                            Aksi::Darat => self.naga.alih_darat(&**p, &mut self.kejadian),
                            Aksi::Putar => self.naga.menghindar(if i.x.abs() > 0.2 { i.x } else { 0.0 }, &mut self.kejadian),
                            Aksi::Ganti(n) => laga.ganti = Some(n),
                            Aksi::Jeda | Aksi::Keahlian | Aksi::Menu => {}
                        }
                    }
                }
                self.langkah(dt * self.laga.laju_waktu(), &i);
                self.dengan_laga(|g, l| g.langkah(dt, l, &laga));
                self.laga.terbang(&self.kejadian);
                self.naga.guncang = self.naga.guncang.max(self.laga.keluar.guncang);
                self.turuti();
                if self.layar != Layar::Terbang {
                    return;
                }
                if !self.laga.sibuk() && let Some(h) = self.hasil.take() {
                    self.buka_menu(LayarUi::Hasil(h));
                }
                self.sisa_simpan -= dt;
                if self.sisa_simpan <= 0.0 {
                    self.simpan();
                }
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

    fn bunyikan(&mut self, dt: f32) {
        let h = self.kamera.lihat().inverse();
        for b in self.laga.keluar.bunyi.drain(..) {
            self.suara.putar(&b, self.kamera.pos, h.x_axis.truncate());
        }
        let terbang = self.layar == Layar::Terbang && self.menu == LayarUi::Tidak;
        self.suara.langkah(
            dt,
            &KeadaanMusik {
                pulau: self.nomor_pulau(),
                judul: matches!(self.layar, Layar::Judul | Layar::Muat),
                tegang: self.laga.tempur.tegang(),
                bos: self.laga.tempur.bos().is_some(),
                ulti: self.laga.sedang_ulti(),
                malam: halus(0.12, -0.08, arah_matahari(self.jam).y),
                laju: if terbang { self.naga.laju } else { 0.0 },
                jeda: !terbang && self.sudah_main,
            },
        );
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
            if self.layar == Layar::Judul && !self.diam {
                let p = &self.pembuka;
                let b = p.bidikan();
                let (kam, lihat, fov) = self.kamera.sambung(b.kam, b.tatap, b.fov, 0.0);
                self.pelukis.gambar(&Adegan { waktu: self.waktu, dt, jam: self.jam, lihat, kam, fov, laju: 0.0, sapu: 0.0, naga: Some(&self.laga.tampil_bara(p.naga())), naga_lain: &[], gambar: &[], pulau: 0, pelita: p.pelita(), pita: p.pita(), kabut: Pembuka::KABUT, tirai: p.tirai() });
                return Ok(());
            }
            let n = &self.naga;
            let naga = KeadaanNaga { pos: n.pos, putaran: n.putaran(), kecepatan: n.kecepatan, pose: n.pose(), daya: self.daya };
            let k = &self.kamera;
            let (mut kam, mut lihat, mut fov) = (k.pos, k.lihat(), k.fov);
            // malam dan remang: warga desa menerbangkan pelita
            let pulau = self.nomor_pulau();
            let desa = match &self.tahap {
                Tahap::Main(p) if pulau > 0 => p.cari(JenisTitik::Desa, 0).map_or(Vec3::ZERO, |t| t.pos) + Vec3::Y * 90.0,
                _ => Vec3::new(40.0, 140.0, 560.0),
            };
            let mut pelita = Pelita { pusat: desa, kotak: Vec3::new(760.0, 260.0, 760.0), kuat: halus(0.24, 0.02, arah_matahari(self.jam).y), raka: None };
            let mut pita = [halus(44.0, 90.0, n.laju).max(self.daya * 0.5), 1.6];
            let mut kabut = 1.0;
            if let Some(a) = &self.alih {
                kabut = campur(1.0, Pembuka::KABUT, halus(PADAM, 0.0, a.lama));
                if a.lama < AYUN {
                    let t = halus(0.0, AYUN, a.lama);
                    (kam, lihat, fov) = k.sambung(n.pos + a.dari.kam, n.pos + a.dari.tatap, a.dari.fov, t);
                }
                let sisa = halus(PADAM, PADAM * 0.3, a.lama);
                let raka = a.pelita.raka.map(|(p, t)| (p + Vec3::Y * a.lama * 1.5, t * sisa));
                pelita = Pelita { pusat: Vec3::new(n.pos.x, a.pelita.pusat.y, n.pos.z), kuat: sisa, raka, ..a.pelita };
                pita = [pita[0].max(0.75 * halus(6.0, 0.0, a.lama)), 1.6 + halus(3.0, 0.0, a.lama)];
            }
            if let Some((mata, tatap, kuat)) = self.laga.kamera() {
                let buta = if let Tahap::Main(p) = &self.tahap { terhalang(p.as_ref(), mata, tatap) } else { 0.0 };
                // naik cepat saat terhalang, turun pelan supaya bidikan tidak berkedut
                self.angkat += (buta - self.angkat) * (1.0 - (-dt * if buta > self.angkat { 14.0 } else { 1.5 }).exp());
                (kam, lihat, fov) = k.sambung(mata + Vec3::Y * self.angkat.max(buta * 0.8), tatap, 1.05, 1.0 - kuat.min(1.0));
            } else {
                self.angkat = 0.0;
            }
            self.vp = glam::camera::rh::proj::opengl::perspective(fov, self.pelukis.aspek(), 0.6, 14_000.0) * lihat;
            self.pelukis.gambar(&Adegan { waktu: self.waktu, dt, jam: self.jam, lihat, kam, fov, laju: n.laju, sapu: n.sapu, naga: Some(&self.laga.tampil(naga)), naga_lain: &self.laga.keluar.naga, gambar: &self.laga.keluar.gambar, pulau, pelita, pita, kabut, tirai: [0.0; 4] });
            if self.layar == Layar::Terbang && !self.diam {
                self.ui.hud(&self.laga.hud(&self.vp, self.naga.pos));
            }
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

    /// Lihat `sb_uji` di jembatan. Jawabannya keadaan tempur dalam JSON.
    pub fn uji(&mut self, perintah: &str) -> String {
        let (nama, angka) = perintah.split_once(':').unwrap_or((perintah, ""));
        let n: u8 = angka.parse().unwrap_or(0);
        let depan = self.naga.pos + self.naga.depan * 120.0;
        match nama {
            "musuh" => self.laga.uji_musuh(n, depan, self.nomor_pulau()),
            "bos" => self.laga.tempur.munculkan_bos(n, depan + self.naga.depan * 120.0, 1),
            "ulti" => self.dengan_laga(|g, l| g.uji_ulti(n, l)),
            "pulau" => self.pindah_pulau(n.min(6)),
            // terbang lagi dari desa, waktu berjalan
            "desa" => {
                self.diam = false;
                self.pindah("desa");
            }
            "naga" => {
                self.laga.uji_naga(n);
                self.turuti();
            }
            // `taruh:x,y,z,hadap`
            "taruh" => {
                let v: Vec<f32> = angka.split(',').filter_map(|s| s.parse().ok()).collect();
                if let [x, y, z, hadap] = v[..] {
                    self.naga.taruh(Vec3::new(x, y, z), hadap);
                    self.kamera.lompat(hadap);
                }
            }
            // `tujuan:3.1`: langsung ke tujuan kedua misi nomor 3
            "tujuan" => {
                let (misi, ke) = angka.split_once('.').unwrap_or((angka, "0"));
                self.laga.cerita.uji_tujuan(misi.parse().unwrap_or(0), ke.parse().unwrap_or(0));
            }
            "" => {}
            _ => match sb_ui::baca_aksi(perintah) {
                Some(AksiUi::Buka(l)) => self.buka_menu(l),
                Some(AksiUi::Tutup) => self.buka_menu(LayarUi::Tidak),
                Some(a) => {
                    self.dengan_laga(|g, l| g.aksi(&a, l));
                    self.turuti();
                }
                None => return "perintah tidak dikenal".into(),
            },
        }
        self.laga.ringkas()
    }

    /// Satu bingkai film; lihat `film.rs`. `hidup` menjalankan permainan juga, dan kamera kosong memakai kamera permainan.
    /// Jawabannya letak, arah, dan laju naga pemain, 1 selama jurus berjalan, lalu pasangan nomor dan kuatnya bunyi.
    pub fn film(&mut self, kamera: &[f32], naga: &[f32], gambar: &[f32], dt: f32, hidup: bool) -> Result<Vec<f32>, String> {
        self.diam = true;
        let mut bunyi = vec![];
        if hidup {
            self.main_kan(dt);
            // penata suara film memakai saat kejadian yang sebenarnya
            for b in self.laga.keluar.bunyi.drain(..) {
                let nomor = sb_suara::sintesis::semua().iter().position(|x| *x == b.bunyi).unwrap_or(0);
                bunyi.extend([nomor as f32, b.kuat]);
            }
        } else {
            self.waktu += dt;
        }
        let (w, h) = (self.kanvas.width(), self.kanvas.height());
        let gerak = if hidup { dt * self.laga.laju_waktu() } else { dt };
        let Some(b) = crate::film::Bidik::baca(kamera) else {
            self.lukis(w, h, gerak)?;
            return Ok([self.kabar_film(), bunyi].concat());
        };
        self.jam = b.jam;
        self.pelukis.ukuran(w, h, 1.0)?;
        let mut pemain = crate::film::naga(naga);
        let mut benda = crate::film::gambar(gambar);
        if hidup {
            let n = &self.naga;
            let keadaan = KeadaanNaga { pos: n.pos, putaran: n.putaran(), kecepatan: n.kecepatan, pose: n.pose(), daya: self.daya };
            pemain.insert(0, self.laga.tampil(keadaan));
            pemain.extend_from_slice(&self.laga.keluar.naga);
            benda.extend_from_slice(&self.laga.keluar.gambar);
        }
        let pelita = Pelita { pusat: b.pusat, kotak: Vec3::new(640.0, 236.0, 640.0), kuat: b.pelita, raka: None };
        let (utama, lain) = if hidup || crate::film::bertunggangan(naga) { (pemain.first(), pemain.get(1..).unwrap_or_default()) } else { (None, &pemain[..]) };
        self.pelukis.gambar(&Adegan { waktu: self.waktu, dt: gerak, jam: b.jam, lihat: b.lihat, kam: b.kam, fov: b.fov, laju: b.laju, sapu: 0.0, naga: utama, naga_lain: lain, gambar: &benda, pulau: self.nomor_pulau(), pelita, pita: b.pita, kabut: b.kabut, tirai: b.tirai });
        Ok([self.kabar_film(), bunyi].concat())
    }

    fn kabar_film(&self) -> Vec<f32> {
        let n = &self.naga;
        vec![n.pos.x, n.pos.y, n.pos.z, n.depan.x, n.depan.y, n.depan.z, n.laju, self.laga.sedang_ulti() as u8 as f32]
    }

    /// Letak titik penting pulau ini dan tinggi tanah di bawahnya, untuk menata adegan.
    pub fn letak(&self, jenis: u8, nomor: u8) -> Vec<f32> {
        const JENIS: [JenisTitik; 9] = [JenisTitik::Desa, JenisTitik::Menara, JenisTitik::Peti, JenisTitik::Balapan, JenisTitik::Teka, JenisTitik::SarangNaga, JenisTitik::Warga, JenisTitik::Arena, JenisTitik::Sarang];
        let (Tahap::Main(p), Some(j)) = (&self.tahap, JENIS.get(jenis as usize)) else { return vec![] };
        p.cari(*j, nomor).map_or(vec![], |t| vec![t.pos.x, t.pos.y, t.pos.z, p.lantai(t.pos.x, t.pos.z, t.pos.y).tinggi])
    }

    pub fn tanah(&self, x: f32, z: f32) -> f32 {
        if let Tahap::Main(p) = &self.tahap { p.lantai(x, z, 900.0).tinggi } else { 0.0 }
    }

    pub fn siapkan_film(&mut self, w: u32, h: u32, mutu: u32) {
        self.pelukis.mutu = Mutu::dari(mutu);
        self.kanvas.set_width(w);
        self.kanvas.set_height(h);
        self.laga.tempur.bersihkan();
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
