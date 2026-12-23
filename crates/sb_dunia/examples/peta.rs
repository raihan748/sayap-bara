//! Mencetak peta pulau sebagai gambar mentah untuk diperiksa mata.
//! cargo run --release -p sb_dunia --example peta -- <berkas.ppm> [jam] [pulau]
use sb_dunia::{JenisPohon, N, PARUH, Pembangun, SEL};
use sb_kontrak::matahari::arah_matahari;
use std::io::Write;

fn main() {
    let arg: Vec<String> = std::env::args().collect();
    let jam: f32 = arg.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.32);
    let t = std::time::Instant::now();
    let mut b = Pembangun::untuk(arg.get(3).and_then(|s| s.parse().ok()).unwrap_or(0));
    let mut tahap = vec![];
    loop {
        let t0 = std::time::Instant::now();
        let k = b.langkah();
        tahap.push((k, t0.elapsed().as_secs_f32() * 1e3));
        if k == sb_dunia::Kemajuan::Selesai {
            break;
        }
    }
    for (nama, a, z) in [("tinggi", 0.0, 0.4201), ("bahan", 0.4201, 0.7501), ("benda", 0.7501, 0.8201), ("surya", 0.8201, 1.1)] {
        let s: f32 = tahap.iter().filter(|(k, _)| matches!(k, sb_dunia::Kemajuan::Jalan(v) if *v > a && *v <= z)).map(|t| t.1).sum();
        println!("  {nama}: {s:.0} ms");
    }
    let p = b.jadi();
    let atas = p.tinggi.iter().cloned().fold(0.0, f32::max);
    println!("dibangun dalam {:.2?}, pohon {}, rumah {}, puncak {atas:.0} m", t.elapsed(), p.pohon.len(), p.rumah.len());
    let s = arah_matahari(jam);
    let mut g = vec![0u8; N * N * 3];
    for k in 0..N * N {
        let b = &p.bahan[k * 4..][..4];
        let nr = &p.normal[k * 4..][..4];
        let (nx, nz) = (nr[0] as f32 / 127.5 - 1.0, nr[1] as f32 / 127.5 - 1.0);
        let ny = (1.0 - nx * nx - nz * nz).max(0.0).sqrt();
        let mut c = [0.36, 0.58, 0.2];
        for (w, w2) in [(b[2], [0.16, 0.36, 0.14]), (b[3], [0.62, 0.72, 0.28]), (b[1], [0.78, 0.66, 0.44]), (b[0], [0.5, 0.47, 0.43])] {
            for q in 0..3 {
                c[q] += (w2[q] - c[q]) * w as f32 / 255.0;
            }
        }
        let (m, e) = ((jam - 0.25) / 0.25, (0.75 - jam) / 0.25);
        let terang = if m < 1.0 { m > p.surya[k * 2] as f32 / 255.0 } else { e > p.surya[k * 2 + 1] as f32 / 255.0 };
        let l = 0.35 * nr[2] as f32 / 255.0 + if terang { 0.9 * (nx * s.x + ny * s.y + nz * s.z).max(0.0) } else { 0.0 };
        let air = p.tinggi[(k / N) * (N + 1) + k % N] < 0.0;
        for q in 0..3 {
            g[k * 3 + q] = ((if air { [0.12, 0.42, 0.55][q] + nr[3] as f32 / 255.0 * 0.25 } else { c[q] * l * 1.5 }).clamp(0.0, 1.0).powf(0.8) * 255.0) as u8;
        }
    }
    let mut titik = |x: f32, z: f32, c: [u8; 3]| {
        let (i, j) = (((x + PARUH) / SEL) as usize, ((z + PARUH) / SEL) as usize);
        g[(j * N + i) * 3..][..3].copy_from_slice(&c);
    };
    for q in &p.pohon {
        titik(q.x, q.z, match q.jenis {
            JenisPohon::Flamboyan => [220, 80, 50],
            JenisPohon::Kelapa => [150, 190, 70],
            JenisPohon::Batu => [150, 150, 150],
            _ => [30, 80, 30],
        });
    }
    for q in &p.rumah {
        titik(q.x, q.z, [255, 60, 40]);
    }
    let mut f = std::fs::File::create(&arg[1]).unwrap();
    write!(f, "P6 {N} {N} 255\n").unwrap();
    f.write_all(&g).unwrap();
}
