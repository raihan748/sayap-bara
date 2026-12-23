"""Rumah Arunika: joglo, limasan, lumbung, pendopo, gapura. Depan rumah = -y di Blender."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from umum import *

KAYU_TUA, KAYU_MUDA, UKIR = linear("#4a2f1c"), linear("#8a5a32"), linear("#a9743a")
EMAS, GENTENG, GENTENG_TUA = linear("#d9a441"), linear("#84493a"), linear("#57302a")
BATU_, PUTIH, BATA = linear("#9a9184"), linear("#e8dcc0"), linear("#b0583a")
JERAMI_, NYALA, KAIN, GELAP = linear("#b8965a"), linear("#ffc873"), linear("#b3261e"), linear("#1f1510")


def atap(R, ring, warna, bahan, bagi=4, tebal=0.16, dalam=0.55):
    """Atap empat sisi. `ring`: (setengah lebar, setengah dalam, tinggi, angkatan sudut) dari tepi ke puncak."""
    def titik(h, s, t, turun=0.0, ciut=1.0):
        x, y, z, naik = h
        z += naik * abs(t) ** 3 - turun
        x, y = x * ciut, y * ciut
        return [(t * x, -y, z), (x, t * y, z), (-t * x, y, z), (-x, -t * y, z)][s]
    lereng = 0.0
    for k, (a, b) in enumerate(zip(ring, ring[1:])):
        miring = math.hypot(b[2] - a[2], (a[0] - b[0] + a[1] - b[1]) / 2)
        for s in range(4):
            lebar = (a[0], a[1])[s % 2]
            atas = (b[0], b[1])[s % 2]
            if atas < 0.02 and lebar < 0.02:
                continue
            for i in range(bagi):
                t0, t1 = -1 + 2 * i / bagi, -1 + 2 * (i + 1) / bagi
                q = [titik(a, s, t0), titik(a, s, t1), titik(b, s, t1), titik(b, s, t0)]
                uv = [(t0 * lebar, lereng), (t1 * lebar, lereng), (t1 * atas, lereng + miring), (t0 * atas, lereng + miring)]
                w0 = campur(warna[1], warna[0], 0.35 if k == 0 else 0.8)
                w = [w0, w0, warna[0], warna[0]]
                if atas < 0.02:
                    q, uv, w = q[:3], uv[:3], w[:3]
                R.muka(q, w, bahan, uv=uv)
        lereng += miring
    a = ring[0]
    for s in range(4):
        for i in range(bagi):
            t0, t1 = -1 + 2 * i / bagi, -1 + 2 * (i + 1) / bagi
            R.muka([titik(a, s, t0, tebal), titik(a, s, t1, tebal), titik(a, s, t1), titik(a, s, t0)], UKIR, POLOS)
            R.uv_kotak([R.muka([titik(a, s, t0, tebal - .25, dalam), titik(a, s, t1, tebal - .25, dalam), titik(a, s, t1, tebal), titik(a, s, t0, tebal)], KAYU_TUA, KAYU)])


def jurai(R, ring, r, warna):
    """Bubungan di keempat sudut atap."""
    for sx in (-1, 1):
        for sy in (-1, 1):
            R.tabung([(sx * x, sy * y, z + n + .04) for x, y, z, n in ring], r, 4, warna, POLOS)


def tiang(R, x, y, z0, z1, r, rinci, warna=KAYU_MUDA):
    if rinci:
        R.kotak((x, y, z0 + .14), (r * 3.4, r * 3.4, .28), BATU_, BATU, tirus=.7)
        R.tabung([(x, y, z0 + .25), (x, y, z1)], [r, r * .86], 6, lambda t: campur(KAYU_TUA, warna, .4 + .6 * t), KAYU)
        R.kotak((x, y, z1 - .2), (r * 3, r * 3, .22), UKIR, POLOS, tirus=1.25)
    else:
        R.kotak((x, y, (z0 + z1) / 2), (r * 2, r * 2, z1 - z0), warna, KAYU)


def bukaan(R, x, y, z, w, h, sumbu, rinci, pintu=False):
    """Jendela atau pintu yang menyala di malam hari. `sumbu`: arah hadapnya (0 depan, 1 kanan, 2 belakang, 3 kiri)."""
    m = Matrix.Translation((x, y, z)) @ Matrix.Rotation(sumbu * math.pi / 2, 4, "Z")
    P = lambda a, b, c: tuple(m @ Vector((a, -b, c)))
    kaca = lambda x0, x1, z0, z1, d, w_, b, pj: R.muka([P(x0, d, z0), P(x1, d, z0), P(x1, d, z1), P(x0, d, z1)], w_, b, pj, uv=[(x0, z0), (x1, z0), (x1, z1), (x0, z1)])
    kaca(-w / 2, w / 2, 0, h, .03, NYALA, POLOS, 1.0)
    if not rinci:
        return
    t = .11
    for x0, x1, z0, z1 in ((-w / 2 - t, -w / 2, -t, h + t), (w / 2, w / 2 + t, -t, h + t), (-w / 2, w / 2, h, h + t), (-w / 2, w / 2, -t, 0)):
        kaca(x0, x1, z0, z1, .09, UKIR, KAYU, 0)
    if pintu:
        # dua daun pintu terbuka sedikit dengan ukiran emas di atas
        for s in (-1, 1):
            a = [P(s * w / 2, .05, 0), P(s * w * .16, .34, 0), P(s * w * .16, .34, h), P(s * w / 2, .05, h)]
            R.muka(a if s < 0 else a[::-1], KAYU_MUDA, KAYU, uv=[(0, 0), (.8, 0), (.8, h), (0, h)])
            R.muka(a[::-1] if s < 0 else a, KAYU_TUA, KAYU, uv=[(0, 0), (.8, 0), (.8, h), (0, h)])
        kaca(-w * .62, w * .62, h + t, h + t + .34, .10, EMAS, POLOS, 0)
    else:
        for k in range(1, 4):
            u = -w / 2 + w * k / 4
            kaca(u - .03, u + .03, 0, h, .06, KAYU_TUA, POLOS, 0)
        kaca(-w / 2, w / 2, h * .48, h * .54, .07, KAYU_TUA, POLOS, 0)


def lampion(R, x, y, z):
    R.tabung([(x, y, z + .5), (x, y, z + .2)], .02, 3, KAYU_TUA)
    r = (.1, .2, .2, .1)
    M = R.tabung([(x, y, z + .2 - k * .15) for k in range(4)], list(r), 6, NYALA, POLOS)
    for f in M:
        f[R.pijar] = 1.0


def undak(R, y, lebar, tinggi, n):
    for k in range(n):
        h = tinggi * (n - k) / (n + 1)
        R.kotak((0, y - .2 - k * .42, h / 2 - .4), (lebar, .46, h + .8), BATU_, BATU)


def mustaka(R, z, s, rinci):
    """Hiasan puncak keemasan."""
    p = [(0, .30), (.18, .34), (.34, .16), (.55, .26), (.78, .15), (1.3, .02)] if rinci else [(0, .3), (.6, .24), (1.3, .02)]
    R.tabung([(0, 0, z + a * s) for a, _ in p], [b * s for _, b in p], 7 if rinci else 4, EMAS)


def joglo(r):
    R = Rakit()
    R.kotak((0, 0, -.45), (11.6, 10.0, 2.1), BATU_, BATU, lereng=.14 if r else 0)
    if r:
        undak(R, -5.0, 3.2, .6, 3)
    R.kotak((0, .5, 2.1), (8.2, 6.4, 3.0), KAYU_MUDA, KAYU)
    R.kotak((0, .5, 3.75), (8.5, 6.7, .3), UKIR, POLOS)
    X = (-5.1, -1.75, 1.75, 5.1)
    for x in X if r else (-5.1, 5.1):
        for y in (-4.3, 4.3):
            tiang(R, x, y, .6, 3.75, .17, r)
    for y in (-1.4, 1.4) if r else ():
        for x in (-5.1, 5.1):
            tiang(R, x, y, .6, 3.75, .17, r)
    bukaan(R, 0, -2.7, .65, 1.7, 2.3, 0, r, True)
    for x in (-2.7, 2.7):
        bukaan(R, x, -2.7, 1.4, 1.2, 1.2, 0, r)
        bukaan(R, x, 3.7, 1.4, 1.2, 1.2, 2, r)
    bukaan(R, 4.1, .5, 1.4, 1.5, 1.2, 1, r)
    bukaan(R, -4.1, .5, 1.4, 1.5, 1.2, 3, r)
    bawah = [(6.4, 5.6, 3.35, .42), (4.7, 3.95, 4.05, .16), (3.1, 2.35, 5.0, 0)]
    atas = [(3.35, 2.6, 4.85, .22), (2.75, 1.35, 6.35, .05), (2.1, 0, 8.0, .16)]
    if r:
        atap(R, bawah, (GENTENG, GENTENG_TUA), SISIK, 4)
        atap(R, atas, (GENTENG, GENTENG_TUA), SISIK, 4, dalam=.85)
        jurai(R, bawah, .11, GENTENG_TUA)
        jurai(R, atas, .11, GENTENG_TUA)
        R.tabung([(-2.35, 0, 8.32), (-1.2, 0, 8.08), (1.2, 0, 8.08), (2.35, 0, 8.32)], [.06, .16, .16, .06], 5, GENTENG_TUA)
        for x in (-3.2, 3.2):
            lampion(R, x, -4.9, 2.7)
    else:
        atap(R, bawah[::2], (GENTENG, GENTENG_TUA), SISIK, 2, dalam=.7)
        atap(R, atas[::2], (GENTENG, GENTENG_TUA), SISIK, 1, dalam=.9)
    return R


def limasan(r):
    R = Rakit()
    R.kotak((0, 0, -.55), (8.6, 6.6, 1.9), BATU_, BATU, lereng=.1 if r else 0)
    if r:
        undak(R, -3.3, 2.0, .4, 2)
    R.kotak((0, .45, 1.75), (7.2, 4.6, 2.7), PUTIH, POLOS)
    if r:
        for x in (-3.6, -1.2, 1.2, 3.6):
            R.kotak((x, -1.86, 1.75), (.2, .16, 2.7), KAYU_MUDA, KAYU)
        for x in (-3.62, 3.62):
            for y in (-1.8, .45, 2.7):
                R.kotak((x, y, 1.75), (.14, .2, 2.7), KAYU_MUDA, KAYU)
        R.kotak((0, .45, .72), (7.32, 4.72, .55), KAYU_MUDA, KAYU)
        for x in (-3.5, 3.5):
            tiang(R, x, -2.8, .4, 3.0, .13, r)
    bukaan(R, 0, -1.85, .45, 1.3, 2.05, 0, r, True)
    for x in (-2.4, 2.4):
        bukaan(R, x, -1.85, 1.35, 1.1, 1.05, 0, r)
        bukaan(R, x, 2.75, 1.35, 1.1, 1.05, 2, r)
    ring = [(4.6, 3.6, 2.85, .30), (3.35, 1.75, 4.15, .08), (2.3, 0, 5.55, .1)]
    if r:
        atap(R, ring, (GENTENG, GENTENG_TUA), SISIK, 4, dalam=.72)
        jurai(R, ring, .09, GENTENG_TUA)
        R.tabung([(-2.5, 0, 5.8), (0, 0, 5.6), (2.5, 0, 5.8)], [.05, .13, .05], 5, GENTENG_TUA)
        lampion(R, 1.3, -3.0, 2.3)
        # gentong air dan tumpukan kayu
        R.tabung([(-3.0, -2.75, .4), (-3.0, -2.75, .7), (-3.0, -2.75, 1.05), (-3.0, -2.75, 1.15)], [.2, .36, .3, .22], 7, linear("#9c5230"), tutup=True)
        for k in range(3):
            R.tabung([(4.0, -.8, .55 + k * .24), (4.0, 1.4, .55 + k * .24)], .13, 5, KAYU_TUA, KAYU, tutup=True)
    else:
        atap(R, ring[::2], (GENTENG, GENTENG_TUA), SISIK, 2, dalam=.8)
    return R


def lumbung(r):
    R = Rakit()
    for x in (-1.35, 1.35):
        for y in (-1.6, 1.6):
            if r:
                R.kotak((x, y, -.3), (.7, .7, 1.2), BATU_, BATU, tirus=.7)
                R.tabung([(x, y, .25), (x, y, 2.0)], [.16, .13], 6, KAYU_MUDA, KAYU)
                R.tabung([(x, y, 1.55), (x, y, 1.62), (x, y, 1.68)], [.1, .42, .1], 8, KAYU_TUA)
            else:
                R.kotak((x, y, .75), (.3, .3, 2.6), KAYU_MUDA, KAYU)
    R.kotak((0, 0, 2.1), (3.5, 4.1, .24), KAYU_MUDA, KAYU, alas=True)
    p = [(2.2, 2.35), (2.12, 3.2), (1.75, 4.4), (1.1, 5.5), (0, 6.25)] if r else [(2.2, 2.35), (1.75, 4.4), (0, 6.25)]
    lengkung = [(-x, z) for x, z in p] + [(x, z) for x, z in p[-2::-1]]
    v = 0
    for (x0, z0), (x1, z1) in zip(lengkung, lengkung[1:]):
        s = math.hypot(x1 - x0, z1 - z0)
        yb = 2.6 - .3 * halus(3, 6.2, (z0 + z1) / 2) * 0
        R.muka([(x0, yb, z0), (x0, -yb, z0), (x1, -yb, z1), (x1, yb, z1)], campur(JERAMI_, linear("#7d6238"), halus(5.8, 2.2, (z0 + z1) / 2)), JERAMI, uv=[(yb, v), (-yb, v), (-yb, v + s), (yb, v + s)], licin=True)
        v += s
    for y, arah in ((-2.35, 1), (2.35, -1)):
        q = [(x * .95, y, z - .12) for x, z in lengkung]
        R.uv_kotak([R.muka(q[::-1] if arah > 0 else q, linear("#8f6f44"), KAYU)])
    if r:
        for y in (-2.6, 2.6):
            R.tabung([(x, y, z) for x, z in lengkung], .10, 4, linear("#8a6c3c"), JERAMI)
        R.tabung([(0, -2.75, 6.35), (0, 0, 6.28), (0, 2.75, 6.35)], .13, 5, linear("#6e5530"), JERAMI)
    bukaan(R, 0, -2.36, 2.7, .9, 1.2, 0, r)
    if r:
        for k in range(6):
            R.kotak((0, -2.4 - (5 - k) * .16, .3 + k * .34), (.8, .1, .07), KAYU_MUDA, KAYU)
        for x in (-.42, .42):
            R.tabung([(x, -3.3, -.1), (x, -2.35, 2.2)], .05, 4, KAYU_TUA, KAYU)
    return R


def pendopo(r):
    R = Rakit()
    R.kotak((0, 0, -.35), (17.0, 17.0, 2.3), BATU_, BATU, lereng=.2 if r else 0)
    R.kotak((0, 0, .95), (14.6, 14.6, .5), campur(BATU_, PUTIH, .45), BATU, lereng=.1 if r else 0)
    for s in range(4) if r else ():
        c, d = [(0, -1), (1, 0), (0, 1), (-1, 0)][s]
        for k in range(4):
            h = 1.0 * (4 - k) / 5
            R.kotak((c * (8.6 + k * .1) if c else 0, d * (8.6 + k * .1) if d else 0, h / 2 - .4), (4.4 if d else .4 + k * .45, 4.4 if c else .4 + k * .45, h + .8), BATU_, BATU)
    luar = (-6.6, -2.2, 2.2, 6.6)
    for a in luar:
        for b in luar:
            if max(abs(a), abs(b)) > 6 and (r or abs(a) == abs(b)):
                tiang(R, a, b, 1.2, 5.0, .2, r)
    for a in (-2.6, 2.6):
        for b in (-2.6, 2.6):
            tiang(R, a, b, 1.2, 7.2, .28, r, UKIR)
    T = [
        [(9.0, 9.0, 4.55, .6), (6.9, 6.9, 5.35, .2), (5.0, 5.0, 6.3, 0)],
        [(5.6, 5.6, 6.25, .4), (4.2, 4.2, 7.05, .12), (3.0, 3.0, 8.0, 0)],
        [(3.5, 3.5, 7.95, .3), (1.6, 1.6, 9.2, .05), (0, 0, 10.4, 0)],
    ]
    for k, t in enumerate(T):
        if r:
            atap(R, t, (GENTENG, GENTENG_TUA), SISIK, 4, .2, .6)
            jurai(R, t, .13, EMAS if k == 2 else GENTENG_TUA)
        else:
            atap(R, t[::2], (GENTENG, GENTENG_TUA), SISIK, 1 if k else 2, .2, .7)
    mustaka(R, 10.2, .75, r)
    # tungku api di tengah
    R.tabung([(0, 0, 1.2), (0, 0, 1.6), (0, 0, 1.75), (0, 0, 2.1)], [.8, .45, .5, .95], 8 if r else 5, linear("#6b5a3c"), POLOS)
    for f in R.tabung([(0, 0, 2.0), (0, 0, 2.5), (0, 0, 3.1)], [.75, .5, .03], 7 if r else 4, linear("#ff9a3c"), POLOS):
        f[R.pijar] = 1.0
    if r:
        for a, b in ((-4.4, -7.2), (4.4, -7.2), (-4.4, 7.2), (4.4, 7.2)):
            lampion(R, a, b, 4.1)
        for a in (-2.6, 2.6):
            for b in (-2.62, 2.62):
                R.muka([(a - .5, b, 3.4), (a + .5, b, 3.4), (a + .5, b, 6.6), (a - .5, b, 6.6)], KAIN, POLOS)
                R.muka([(a + .5, b, 3.4), (a - .5, b, 3.4), (a - .5, b, 6.6), (a + .5, b, 6.6)], KAIN, POLOS)
    return R


def gapura(r):
    R = Rakit()
    # candi bentar: dua belahan bertingkat, sisi dalamnya rata
    tingkat = [(-1.2, 1.0, 3.9, 3.0), (1.0, 1.35, 3.6, 2.7), (1.35, 3.5, 2.7, 2.0), (3.5, 3.85, 3.2, 2.4), (3.85, 5.4, 2.2, 1.7), (5.4, 5.7, 2.6, 2.0), (5.7, 6.9, 1.6, 1.3), (6.9, 7.15, 1.9, 1.5), (7.15, 8.1, .95, .9)]
    if not r:
        tingkat = [(-1.2, 1.3, 3.9, 3.0), (1.3, 3.8, 2.8, 2.1), (3.8, 5.7, 2.3, 1.8), (5.7, 8.1, 1.4, 1.2)]
    for s in (-1, 1):
        for k, (z0, z1, w, d) in enumerate(tingkat):
            hias = r and k % 2 == 1
            R.kotak((s * (1.5 + w / 2), 0, (z0 + z1) / 2), (w, d, z1 - z0), BATU_ if hias or k == 0 else BATA, BATU, tirus=1 if k else .97)
        mz = 8.05
        R.tabung([(s * 1.9, 0, mz), (s * 1.9, 0, mz + .3), (s * 1.9, 0, mz + .9)], [.3, .26, .02], 6 if r else 3, EMAS)
        if r:
            for z, w in ((3.85, 4.7), (5.7, 4.1), (1.35, 5.1)):
                R.tabung([(s * w, 0, z), (s * (w + .12), 0, z + .35), (s * (w - .05), 0, z + .75)], [.3, .22, .02], 5, BATU_)
            for y in (-1.02, 1.02):
                R.kotak((s * 2.7, y, 2.4), (1.0, .1, 1.3), EMAS, POLOS)
                f = R.muka([(s * 2.7 - .3, y * 1.06, 2.0), (s * 2.7 + .3, y * 1.06, 2.0), (s * 2.7 + .3, y * 1.06, 2.8), (s * 2.7 - .3, y * 1.06, 2.8)][:: 1 if y < 0 else -1], NYALA, POLOS, 1.0)
            # penjor: bambu melengkung dengan janur
            P = [Vector((s * (5.3 - .15 * t - 2.4 * t ** 5), -1.1 - .5 * t, 8.9 * math.sin(t * 1.9) / math.sin(1.571))) for t in [i / 9 for i in range(10)]]
            R.tabung(P, [.09 - .007 * i for i in range(10)], 4, linear("#c9b04e"))
            for i in range(3, 10):
                p = P[i]
                for g in (0, 1):
                    w, h = .16, .9 + .5 * (i == 9)
                    q = [p + Vector((-w, 0, 0)), p + Vector((0, -.02, -h)), p + Vector((w, 0, 0))]
                    R.muka(q if g else q[::-1], linear("#e8cf62") if i % 2 else linear("#f3ead0"))
    return R


if __name__ == "__main__":
    bersih()
    isi = []
    for nama, f in (("joglo", joglo), ("limasan", limasan), ("lumbung", lumbung), ("pendopo", pendopo), ("gapura", gapura)):
        for k in (0, 1):
            o = f(k == 0).jadi(f"{nama}_{k}", balik=False)
            b = pohon_bvh([o])
            isi.append(urai(o, lambda P, N: celah(P, N, b, 5.0, 28 if k == 0 else 16, lantai=0.0) ** 0.9))
    tulis("rumah.sbm", isi)
    simpan("rumah")
