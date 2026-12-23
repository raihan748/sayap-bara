//! Sambungan ke WebAudio. Galat dari browser ditelan: permainan tidak boleh berhenti karena suara.
use crate::gamelan::{Alat, Nada, Pengurut};
use crate::sintesis::{self, LAJU};
use glam::Vec3;
use sb_kontrak::{Bunyi, KeadaanMusik, PesanBunyi, Unsur};
use std::collections::{HashMap, VecDeque};
use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, AudioNode, BiquadFilterNode, BiquadFilterType, GainNode};

const SUARA_MAKS: usize = 24;
const JARAK_MAKS: f32 = 600.0;
const ALAT: [Alat; 8] = [Alat::Pad, Alat::Suling, Alat::Gong, Alat::Saron, Alat::Dawai, Alat::Bonang, Alat::Dung, Alat::Tak];

#[derive(Clone, Copy)]
enum Tugas {
    Alat(Alat),
    Bunyi(Bunyi, u8),
}

struct Mesin {
    ctx: AudioContext,
    musik: GainNode,
    bunyi: GainNode,
    angin: Option<(BiquadFilterNode, GainNode)>,
    antre: VecDeque<Tugas>,
    alat: Vec<(Alat, AudioBuffer)>,
    sampel: HashMap<(Bunyi, u8), AudioBuffer>,
    /// Waktu selesai tiap bunyi yang masih berbunyi.
    aktif: Vec<f64>,
    terakhir: HashMap<Bunyi, f64>,
    pengurut: Pengurut,
    nada: Vec<Nada>,
    giliran: u8,
    bangun_lagi: f32,
}

#[derive(Default)]
pub struct Suara {
    mesin: Option<Mesin>,
    keras: Option<(f32, f32)>,
    jeda: bool,
}

fn penguat(ctx: &AudioContext, nilai: f32, ke: &AudioNode) -> Option<GainNode> {
    let g = ctx.create_gain().ok()?;
    g.gain().set_value(nilai);
    g.connect_with_audio_node(ke).ok()?;
    Some(g)
}

fn penyangga(ctx: &AudioContext, kanal: &[Vec<f32>], laju: f32) -> Option<AudioBuffer> {
    let n = kanal.first()?.len().max(1);
    let b = ctx.create_buffer(kanal.len() as u32, n as u32, laju).ok()?;
    for (i, d) in kanal.iter().enumerate() {
        b.copy_to_channel(d, i as i32).ok()?;
    }
    Some(b)
}

/// Sumber sekali pakai lewat penguat dan penggeser ke `ke`.
fn sumber(ctx: &AudioContext, b: &AudioBuffer, keras: f32, geser: f32, ke: &AudioNode) -> Option<(AudioBufferSourceNode, GainNode)> {
    let s = ctx.create_buffer_source().ok()?;
    s.set_buffer(Some(b));
    let pan = ctx.create_stereo_panner().ok()?;
    pan.pan().set_value(geser.clamp(-1.0, 1.0));
    pan.connect_with_audio_node(ke).ok()?;
    let g = penguat(ctx, keras, &pan)?;
    s.connect_with_audio_node(&g).ok()?;
    Some((s, g))
}

impl Mesin {
    fn baru() -> Option<Mesin> {
        let ctx = AudioContext::new().ok()?;
        let keluaran = ctx.destination();
        let kompresor = ctx.create_dynamics_compressor().ok()?;
        kompresor.threshold().set_value(-14.0);
        kompresor.knee().set_value(12.0);
        kompresor.ratio().set_value(5.0);
        kompresor.attack().set_value(0.004);
        kompresor.release().set_value(0.22);
        kompresor.connect_with_audio_node(&keluaran).ok()?;
        let musik = penguat(&ctx, 0.0, &kompresor)?;
        let bunyi = penguat(&ctx, 0.0, &kompresor)?;

        let sr = ctx.sample_rate();
        if let Ok(gema) = ctx.create_convolver()
            && let Some(b) = penyangga(&ctx, &[sintesis::impuls(sr, 0), sintesis::impuls(sr, 1)], sr)
        {
            gema.set_buffer(Some(&b));
            if gema.connect_with_audio_node(&kompresor).is_ok() {
                for (dari, kirim) in [(&musik, 0.35), (&bunyi, 0.18)] {
                    if let Some(k) = penguat(&ctx, kirim, &gema) {
                        let _ = dari.connect_with_audio_node(&k);
                    }
                }
            }
        }

        let angin = (|| {
            let b = penyangga(&ctx, &[sintesis::angin(LAJU)], LAJU)?;
            let s = ctx.create_buffer_source().ok()?;
            s.set_buffer(Some(&b));
            s.set_loop(true);
            let f = ctx.create_biquad_filter().ok()?;
            f.set_type(BiquadFilterType::Lowpass);
            f.frequency().set_value(300.0);
            let g = penguat(&ctx, 0.0, &bunyi)?;
            f.connect_with_audio_node(&g).ok()?;
            s.connect_with_audio_node(&f).ok()?;
            s.start().ok()?;
            Some((f, g))
        })();

        let mut antre: VecDeque<Tugas> = ALAT.into_iter().map(Tugas::Alat).collect();
        let semua = sintesis::semua();
        for v in 0..3 {
            antre.extend(semua.iter().filter(|b| v < sintesis::jumlah_varian(**b)).map(|b| Tugas::Bunyi(*b, v)));
        }
        let benih = (js_sys::Math::random() * u32::MAX as f64) as u32;
        Some(Mesin { ctx, musik, bunyi, angin, antre, alat: Vec::new(), sampel: HashMap::new(), aktif: Vec::new(), terakhir: HashMap::new(), pengurut: Pengurut::baru(benih), nada: Vec::new(), giliran: 0, bangun_lagi: 0.0 })
    }

    fn jalan(&self) -> bool {
        self.ctx.state() == AudioContextState::Running
    }

    fn rangkai_satu(&mut self) {
        match self.antre.pop_front() {
            Some(Tugas::Alat(a)) => {
                if let Some(b) = penyangga(&self.ctx, &[sintesis::alat(a, LAJU)], LAJU) {
                    self.alat.push((a, b));
                }
            }
            Some(Tugas::Bunyi(x, v)) => {
                if let Some(b) = penyangga(&self.ctx, &[sintesis::rangkai(x, v, LAJU)], LAJU) {
                    self.sampel.insert((x, v), b);
                }
            }
            None => {}
        }
    }

    fn bunyikan(&mut self, x: Bunyi, keras: f32, geser: f32) {
        let n = sintesis::jumlah_varian(x);
        self.giliran = self.giliran.wrapping_add(1);
        let pilih = self.giliran % n;
        let Some(b) = (0..n).find_map(|i| self.sampel.get(&(x, (pilih + i) % n))) else {
            // Belum dirakit: dahulukan untuk bingkai berikutnya.
            if let Some(i) = self.antre.iter().position(|t| matches!(t, Tugas::Bunyi(y, _) if *y == x))
                && let Some(t) = self.antre.remove(i)
            {
                self.antre.push_front(t);
            }
            return;
        };
        let kini = self.ctx.current_time();
        self.aktif.retain(|t| *t > kini);
        if self.aktif.len() >= SUARA_MAKS {
            return;
        }
        let Some((s, _)) = sumber(&self.ctx, b, keras, geser, &self.bunyi) else { return };
        let laju = 0.96 + 0.08 * js_sys::Math::random() as f32;
        s.playback_rate().set_value(laju);
        if s.start().is_ok() {
            self.aktif.push(kini + b.duration() / laju as f64);
        }
    }

    fn mainkan(&self, n: &Nada) {
        let Some((_, b)) = self.alat.iter().find(|(a, _)| *a == n.alat) else { return };
        let Some((s, g)) = sumber(&self.ctx, b, n.keras, n.geser, &self.musik) else { return };
        s.playback_rate().set_value(n.frek / sintesis::dasar_alat(n.alat));
        if s.start_with_when(n.waktu).is_err() {
            return;
        }
        if matches!(n.alat, Alat::Suling | Alat::Pad) {
            let lepas = n.waktu + n.panjang as f64;
            let _ = g.gain().set_value_at_time(n.keras, n.waktu);
            let _ = g.gain().set_target_at_time(0.0, lepas, 0.12);
            let jadwal: &web_sys::AudioScheduledSourceNode = s.as_ref();
            let _ = jadwal.stop_with_when(lepas + 0.7);
        }
    }
}

impl Suara {
    /// Panggil dari dalam sentuhan atau ketukan pertama pemain.
    pub fn hidupkan(&mut self) -> Result<(), String> {
        if self.mesin.is_none() {
            self.mesin = Mesin::baru();
            self.terapkan();
        }
        let m = self.mesin.as_ref().ok_or("WebAudio tidak tersedia")?;
        if !m.jalan() {
            let _ = m.ctx.resume();
        }
        Ok(())
    }

    /// 0..1
    pub fn keras(&mut self, musik: f32, bunyi: f32) {
        let baru = Some((musik.clamp(0.0, 1.0), bunyi.clamp(0.0, 1.0)));
        if self.keras != baru {
            self.keras = baru;
            self.terapkan();
        }
    }

    fn terapkan(&self) {
        let Some(m) = &self.mesin else { return };
        let (musik, bunyi) = self.keras.unwrap_or((0.8, 1.0));
        let kini = m.ctx.current_time();
        let redup = if self.jeda { 0.3 } else { 1.0 };
        let _ = m.musik.gain().set_target_at_time(musik * 0.7 * redup, kini, 0.15);
        let _ = m.bunyi.gain().set_target_at_time(bunyi, kini, 0.05);
    }

    pub fn putar(&mut self, p: &PesanBunyi, telinga: Vec3, kanan: Vec3) {
        let Some(m) = &mut self.mesin else { return };
        if !m.jalan() {
            return;
        }
        let (mut keras, mut geser) = (p.kuat.clamp(0.0, 1.5), 0.0);
        if let Some(pos) = p.pos {
            let arah = pos - telinga;
            let jarak = arah.length();
            if !jarak.is_finite() || jarak > JARAK_MAKS {
                return;
            }
            keras *= (1.0 - jarak / JARAK_MAKS).powi(2);
            geser = arah.normalize_or_zero().dot(kanan.normalize_or_zero()) * 0.8 * (jarak / 20.0).min(1.0);
        }
        if keras < 0.01 {
            return;
        }
        let kini = m.ctx.current_time();
        if m.terakhir.get(&p.bunyi).is_some_and(|t| kini - t < 0.045) {
            return;
        }
        m.terakhir.insert(p.bunyi, kini);
        m.bunyikan(p.bunyi, keras, geser);
        // Puncak pamungkas menumpang gong panjang dan dentum tanah supaya berdentum.
        if matches!(p.bunyi, Bunyi::UltiPuncak(u) if u != Unsur::Angin) {
            m.bunyikan(Bunyi::Gong, keras * 0.7, geser);
            m.bunyikan(Bunyi::Darat, keras * 0.8, geser);
        }
    }

    /// Tiap bingkai: deru angin dan pengurut nada.
    pub fn langkah(&mut self, dt: f32, k: &KeadaanMusik) {
        if self.jeda != k.jeda {
            self.jeda = k.jeda;
            self.terapkan();
        }
        let Some(m) = &mut self.mesin else { return };
        m.rangkai_satu();
        if !m.jalan() {
            m.bangun_lagi -= dt;
            if m.bangun_lagi <= 0.0 {
                m.bangun_lagi = 1.0;
                let _ = m.ctx.resume();
            }
            return;
        }
        let kini = m.ctx.current_time();
        if let Some((saring, g)) = &m.angin {
            let p = (k.laju / 118.0).clamp(0.0, 1.0);
            let diam = if k.jeda || k.judul { 0.25 } else { 1.0 };
            let _ = saring.frequency().set_target_at_time(220.0 + 2600.0 * p * p, kini, 0.2);
            let _ = g.gain().set_target_at_time((0.03 + 0.45 * p.powf(1.5)) * diam, kini, 0.25);
        }
        // Tunggu sampel alat lengkap supaya pembukaan judul tidak hilang.
        if m.alat.len() < ALAT.len() {
            return;
        }
        let mut nada = std::mem::take(&mut m.nada);
        m.pengurut.maju(kini, kini + 0.2, k, &mut nada);
        for n in &nada {
            m.mainkan(n);
        }
        nada.clear();
        m.nada = nada;
    }
}
