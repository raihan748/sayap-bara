"""Bangunan dan benda adat enam pulau lain, ditambah penjor, umbul-umbul, dan meru untuk Arunika.

Depan = -y di Blender. Bentuknya disederhanakan dari aslinya; ciri yang harus terbaca dari udara
(menara atap Sumba, gonjong Minang, pelana Batak, perahu Toraja) dijaga lebih dulu daripada rincian.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from umum import *
from rumah import BATA, BATU_, EMAS, GENTENG_TUA, KAIN, KAYU_MUDA, KAYU_TUA, NYALA, PUTIH, UKIR, atap, bukaan, jurai, lampion, tiang

ALANG = (linear("#b89a60"), linear("#77603a"))
ALANG_TUA = (linear("#8f7a52"), linear("#55452c"))
IJUK = (linear("#4a3b33"), linear("#231a16"))
SIRAP = (linear("#7a5038"), linear("#452a1f"))
MERAH, HITAM, KUNING = linear("#a8321f"), linear("#2a1d18"), linear("#e0a838")
KAPUR, PASIR_, ANYAM, BAMBU = linear("#cfc3ab"), linear("#b99a72"), linear("#a98557"), linear("#b89a4e")
NILA, LAYAR_, DAUN_ = linear("#27406e"), linear("#f1e4c8"), linear("#6d8a3c")
nol, satu = lambda u: 0.0, lambda u: 1.0


class Pelana:
    """Atap dua sisi berbubungan lengkung. Bubungan sejajar y, u -1 depan .. 1 belakang, v 0 tepi .. 1 bubungan."""

    def __init__(self, L, Lr, W, ze, zr, bub=nol, tepi=nol, lebar=satu, cekung=1.0, pusat=(0, 0, 0), arah=0.0):
        self.a = (L, Lr, W, ze, zr, bub, tepi, lebar, cekung)
        self.m = Matrix.Translation(pusat) @ Matrix.Rotation(arah, 4, "Z")

    def lokal(self, u, v, s, turun=0.0):
        L, Lr, W, ze, zr, bub, tepi, lebar, cekung = self.a
        f = v ** cekung
        return Vector((s * W * lebar(u) * (1 - v), u * (L + (Lr - L) * v), (ze + tepi(u)) * (1 - f) + (zr + bub(u)) * f - turun))

    def titik(self, u, v, s=0, turun=0.0):
        return self.m @ self.lokal(u, v, s, turun)

    def pasang(self, R, warna, bahan=JERAMI, nu=12, nv=4, tebal=0.3, lis=UKIR):
        L, _, W, ze, zr, *_ = self.a
        miring = math.hypot(W, zr - ze)
        U = [-1 + 2 * i / nu for i in range(nu + 1)]
        V = [j / nv for j in range(nv + 1)]
        gelap = campur(warna[1], (0, 0, 0), .35)
        for s in (-1, 1):
            G = [[R.bm.verts.new(self.titik(u, v, s)) for v in V] for u in U]
            B = [[R.bm.verts.new(self.titik(u, v, s, tebal * (1 - .4 * v))) for v in V] for u in U]
            w = [campur(warna[1], warna[0], .15 + .85 * v) for v in V]
            for i in range(nu):
                for j in range(nv):
                    q = [G[i][j], G[i + 1][j], G[i + 1][j + 1], G[i][j + 1]]
                    uv = [(U[i] * L, V[j] * miring), (U[i + 1] * L, V[j] * miring), (U[i + 1] * L, V[j + 1] * miring), (U[i] * L, V[j + 1] * miring)]
                    c = [w[j], w[j], w[j + 1], w[j + 1]]
                    k = [B[i][j], B[i][j + 1], B[i + 1][j + 1], B[i + 1][j]]
                    if s < 0:
                        q, uv, c, k = q[::-1], uv[::-1], c[::-1], k[::-1]
                    R.muka(q, c, bahan, uv=uv, licin=True)
                    R.muka(k, gelap, POLOS)
                q = [self.titik(U[i], 0, s, tebal), self.titik(U[i + 1], 0, s, tebal), self.titik(U[i + 1], 0, s), self.titik(U[i], 0, s)]
                R.muka(q if s > 0 else q[::-1], warna[1], POLOS)
            for i, balik in ((0, s > 0), (nu, s < 0)):
                for j in range(nv):
                    q = [self.titik(U[i], V[j], s, tebal * (1 - .4 * V[j])), self.titik(U[i], V[j], s), self.titik(U[i], V[j + 1], s), self.titik(U[i], V[j + 1], s, tebal * (1 - .4 * V[j + 1]))]
                    R.muka(q[::-1] if balik else q, lis, POLOS)
        return self

    def ujung(self, R, u, warna, bahan=UKIRAN, nv=4, turun=.25, dari=0.0, sampai=1.0):
        """Bidang segitiga penutup atap di potongan `u`."""
        V = [dari + (sampai - dari) * j / nv for j in range(nv + 1)]
        q = [self.lokal(u, v, 1, turun) for v in V] + [self.lokal(u, v, -1, turun) for v in V[::-1]]
        if sampai >= 1:
            q.pop(nv + 1)
        if u > 0:
            q.reverse()
        R.muka([self.m @ p for p in q], warna, bahan, uv=[(p.x, p.z) for p in q])

    def runcing(self, R, panjang, r=.26, warna=EMAS, sisi=5):
        """Ujung bubungan yang menjulang (gonjong)."""
        for u in (-1, 1):
            a, b = self.titik(u * .94, 1), self.titik(u, 1)
            d = (b - a).normalized()
            R.tabung([a, b, b + (d + Vector((0, 0, .8))).normalized() * panjang], [r * 1.3, r, .02], sisi, lambda t: campur(IJUK[1], warna, halus(.5, .8, t)))


def cincin(R, r0, z0, r1, z1, n, warna, bahan=POLOS):
    """Sisi bawah tritisan bundar, menghadap ke bawah."""
    P = lambda r, z, k: (r * math.cos(k / n * math.tau), r * math.sin(k / n * math.tau), z)
    for k in range(n):
        R.muka([P(r0, z0, k + 1), P(r0, z0, k), P(r1, z1, k), P(r1, z1, k + 1)], warna, bahan)


def kaki(R, X, Y, z0, z1, t, r, warna=KAYU_TUA):
    for x in X:
        for y in Y:
            if r:
                R.tabung([(x, y, z0), (x, y, z1)], [t, t * .9], 6, warna, KAYU)
            else:
                R.kotak((x, y, (z0 + z1) / 2), (t * 2, t * 2, z1 - z0), warna, KAYU)


def tangga(R, y0, z1, w, maju, n):
    for k in range(n):
        f = (k + .5) / n
        R.kotak((0, y0 - maju * (1 - f), z1 * f), (w, maju / n * .8, .1), KAYU_MUDA, KAYU, alas=True)
    for x in (-w / 2, w / 2):
        R.tabung([(x, y0 - maju, 0), (x, y0, z1)], .07, 4, KAYU_TUA, KAYU)


def tanduk(R, x, y, z, s, sisi=4):
    """Sepasang tanduk kerbau."""
    for a in (-1, 1):
        R.tabung([(x + a * q * s, y - .1 * s * q, z + h * s) for q, h in ((.05, 0), (.45, .02), (.85, .22), (1.02, .6))], [.1 * s, .09 * s, .06 * s, .01], sisi, lambda t: campur(linear("#5c5046"), HITAM, t))


def kain(R, x0, x1, y, z0, z1, warna, ruas=3):
    """Kain tergantung dari atas; u = jarak dari palang supaya goyangnya makin ke bawah makin besar."""
    for i in range(ruas):
        a, b = z1 + (z0 - z1) * i / ruas, z1 + (z0 - z1) * (i + 1) / ruas
        q = [(x0, y, b), (x1, y, b), (x1, y, a), (x0, y, a)]
        uv = [(z1 - b, x0), (z1 - b, x1), (z1 - a, x1), (z1 - a, x0)]
        R.muka(q, warna, TENUN, uv=uv)
        R.muka(q[::-1], warna, TENUN, uv=uv[::-1])


def panji(R, x, y, z0, tinggi, warna, r, lengkung=1.0):
    """Umbul-umbul: kain memanjang di tiang bambu yang ujungnya merunduk."""
    n = 6 if r else 3
    P = [Vector((x + lengkung * 1.5 * (i / n) ** 4, y, z0 + tinggi * (i / n) - .8 * lengkung * (i / n) ** 5)) for i in range(n + 1)]
    R.tabung(P, [.09 - .05 * i / n for i in range(n + 1)], 4 if r else 3, BAMBU)
    for i in range(1, n):
        w0, w1 = (.95 * (1 - .55 * k / n) for k in (i, i + 1))
        a, b = P[i], P[i + 1]
        q = [a, a + Vector((w0, 0, -.1)), b + Vector((w1, 0, -.1)), b]
        uv = [(0, a.z), (w0, a.z), (w1, b.z), (0, b.z)]
        R.muka(q, warna, TENUN, uv=uv)
        R.muka(q[::-1], warna, TENUN, uv=uv[::-1])


# ------------------------------------------------------------ Arunika: Jawa dan Bali
def penjor(r):
    R = Rakit()
    n = 11 if r else 6
    f = lambda t: Vector((3.4 * t ** 4.2, 0, 11.2 * math.sin(t * 1.86) / .958 - .1))
    P = [f(i / n) for i in range(n + 1)]
    R.tabung(P, [.16 - .010 * i for i in range(n + 1)] if r else .11, 4 if r else 3, lambda t: campur(BAMBU, linear("#e6d27a"), t))
    for i in range(1, n + 1):
        p, w = P[i], .52 if i % 2 else .36
        h = 1.3 + .3 * (i % 3) + (1.9 if i == n else 0)
        for a in (0, 1) if r else (0,):
            e = Vector((w, 0, 0)) if a == 0 else Vector((0, w, 0))
            q = [p - e, p + e, p + e * .3 + Vector((0, 0, -h)), p - e * .3 + Vector((0, 0, -h))]
            c = [linear("#e9cf5a"), linear("#e9cf5a"), linear("#f6edcf"), linear("#f6edcf")]
            R.muka(q[::-1], c)
            R.muka(q, c)
    if r:
        R.kotak((0, -.35, 1.7), (.7, .5, .6), BAMBU, KAYU)
        atap(R, [(.55, .45, 2.0, .05), (.02, .02, 2.6, 0)], ALANG, JERAMI, 1, .06, .8)
        kain(R, -.35, .35, -.62, .8, 1.9, KUNING, 2)
    return R


def umbul(r):
    R = Rakit()
    panji(R, -2.6, .3, -.4, 7.6, MERAH, r)
    panji(R, .2, .9, -.4, 8.6, KUNING, r)
    panji(R, 2.9, .2, -.4, 7.4, PUTIH, r)
    # tedung dua tingkat
    for x, z, s in ((-1.2, 4.6, 1.0), (1.9, 4.2, .9)):
        R.tabung([(x, -1.0, -.3), (x, -1.0, z + .7)], .06, 4 if r else 3, KAYU_TUA)
        for k, (j, h) in enumerate(((1.25, 0), (.72, .62)) if r else ((1.25, 0),)):
            j *= s
            w = KUNING if x < 0 else PUTIH
            m = 10 if r else 6
            for f in R.tabung([(0, 0, z + h - .42), (0, 0, z + h - .04), (0, 0, z + h), (0, 0, z + h + .42)] if r else [(0, 0, z), (0, 0, z + .5)], [j * 1.02, j * 1.04, j, .03] if r else [j, .03], m, lambda t: campur(EMAS, w, halus(.05, .4, t))):
                for v in f.verts:
                    if not v.tag:
                        v.co += Vector((x, -1.0, 0))
                        v.tag = True
            cincin_geser(R, x, -1.0, j, z + h - .4, m)
    return R


def cincin_geser(R, x, y, j, z, m):
    for k in range(m):
        a, b = k / m * math.tau, (k + 1) / m * math.tau
        R.muka([(x + j * math.cos(b), y + j * math.sin(b), z), (x + j * math.cos(a), y + j * math.sin(a), z), (x, y, z + .5)], campur(KAIN, HITAM, .3))


def meru(r):
    """Meru Bali: atap ijuk bertingkat ganjil."""
    R = Rakit()
    R.kotak((0, 0, -.3), (8.6, 8.6, 2.0), BATU_, BATU, lereng=.2 if r else 0)
    R.kotak((0, 0, 1.2), (6.2, 6.2, 1.1), BATA, BATU, tirus=.94)
    R.kotak((0, 0, 1.95), (5.0, 5.0, .5), campur(BATU_, PUTIH, .4), UKIRAN)
    R.kotak((0, 0, 3.2), (3.0, 3.0, 2.2), MERAH, UKIRAN)
    for x in (-1.9, 1.9):
        for y in (-1.9, 1.9):
            tiang(R, x, y, 2.1, 4.3, .13, r, EMAS)
    bukaan(R, 0, -1.52, 2.25, .9, 1.6, 0, r)
    if r:
        for k in range(3):
            R.kotak((0, -3.2 - k * .4, 1.5 - k * .5 - .45), (1.8, .5, 1.0), BATU_, BATU)
    z = 4.1
    for k in range(5):
        s = 1 - k * .165
        q = [(3.5 * s, 3.5 * s, z, .22), (2.5 * s, 2.5 * s, z + .75, .05), (1.15 * s, 1.15 * s, z + 1.55, 0)]
        if k == 4:
            q[-1] = (.02, .02, z + 2.0, 0)
        atap(R, q if r else q[::2], IJUK, JERAMI, 3 if r else 1, .22, .7)
        if k < 4:
            R.kotak((0, 0, z + 1.75), (1.9 * s, 1.9 * s, .7), KAYU_MUDA if k % 2 else EMAS, UKIRAN if r else POLOS)
        z += 1.95
    R.tabung([(0, 0, z - .2), (0, 0, z + .3), (0, 0, z + 1.3)], [.22, .26, .02], 6 if r else 3, EMAS)
    return R


# ------------------------------------------------------------ Gurun Kencana: Sumba dan candi Jawa Kuno
def _uma(r, menara):
    R = Rakit()
    R.kotak((0, 0, -.6), (13.2, 13.2, 1.5), KAPUR, BATU, lereng=.2 if r else 0)
    X = (-5.3, -1.9, 1.9, 5.3)
    kaki(R, X if r else (-5.3, 5.3), X if r else (-5.3, 5.3), .1, 3.4, .2, r)
    R.kotak((0, 0, 1.6), (12.4, 12.4, .3), BAMBU, KAYU, alas=True)
    R.kotak((0, .2, 2.9), (9.2, 9.0, 2.4), ANYAM, UKIRAN)
    # dua pintu depan
    for x in (-2.7, 2.7):
        bukaan(R, x, -4.32, 1.8, 1.2, 1.9, 0, r, True)
    for s, x in ((1, 4.62), (3, -4.62)):
        bukaan(R, x, .3, 2.4, 1.3, .9, s, r)
    if r:
        R.tabung([(-6.1, -6.1, 2.4), (6.1, -6.1, 2.4)], .09, 4, BAMBU)
        for k in range(3):
            tanduk(R, 0, -4.6, 2.2 + k * .55, 1.0 - k * .16)
        tangga(R, -6.2, 1.7, 1.4, 1.5, 4)
    B = [(7.7, 7.7, 2.75, 0), (6.1, 6.1, 3.95, 0), (3.1, 3.1, 6.6, 0)] if menara else [(7.7, 7.7, 2.75, 0), (5.2, 4.8, 4.8, 0), (2.6, .02, 7.6, 0)]
    atap(R, B if r else B[::2], ALANG, JERAMI, 5 if r else 2, .4, .7)
    if menara:
        T = [(3.3, 3.3, 6.35, 0), (2.35, 2.0, 9.4, 0), (1.75, 1.0, 12.4, 0), (1.6, .3, 14.6, 0)]
        atap(R, T if r else [T[0], T[-1]], ALANG, JERAMI, 3 if r else 1, .3, .8)
        R.tabung([(-2.0, 0, 14.75), (2.0, 0, 14.75)], [.26, .26], 6 if r else 3, ALANG[1], JERAMI, tutup=True)
        for s in (-1, 1):
            R.tabung([(s * 1.45, 0, 14.5), (s * 1.55, 0, 15.6), (s * 1.75, 0, 16.5)], [.16, .13, .05], 5 if r else 3, KAYU_TUA, KAYU)
    else:
        R.tabung([(-2.9, 0, 7.75), (2.9, 0, 7.75)], .24, 5 if r else 3, ALANG[1], JERAMI, tutup=True)
    return R


def uma(r):
    return _uma(r, True)


def uma_kecil(r):
    return _uma(r, False)


def kubur(r):
    """Kubur batu: lempeng besar di atas kaki batu, dengan batu tegak berukir."""
    R = Rakit()
    R.kotak((0, 0, 0), (6.4, 4.6, 1.0), KAPUR, BATU, tirus=.94)
    for x in (-1.9, 1.9):
        for y in (-1.2, 1.2):
            R.kotak((x, y, 1.3), (.7, .7, 1.8), KAPUR, BATU, tirus=.9)
    R.kotak((0, 0, 1.1), (2.6, 1.7, 1.3), campur(KAPUR, BATU_, .5), UKIRAN)
    R.kotak((0, 0, 2.55), (5.6, 3.7, .8), campur(KAPUR, PUTIH, .3), BATU, tirus=1.05, lereng=.15 if r else 0, alas=True)
    R.kotak((3.7, 0, 1.9), (.5, 1.7, 4.4), KAPUR, UKIRAN, tirus=.86)
    if r:
        R.kotak((3.7, 0, 4.4), (.5, 2.3, .8), KAPUR, UKIRAN, tirus=.5)
        for x in (-1.6, 1.6):
            tanduk(R, x, 0, 2.95, .8)
    return R


def ratna(R, x, y, z, s, r):
    p = [(0, .5), (.35, .62), (.7, .55), (.95, .25), (1.15, .3), (1.8, .03)] if r else [(0, .55), (.7, .5), (1.8, .03)]
    R.tabung([(x, y, z + a * s) for a, _ in p], [b * s for _, b in p], 7 if r else 4, PASIR_, BATU)


def candi(r):
    R = Rakit()
    w = campur(BATU_, PASIR_, .55)
    T = [(-3.0, 1.0, 11.6), (1.0, 1.5, 12.2), (1.5, 2.6, 10.4), (2.6, 3.0, 11.0)] if r else [(-3.0, 1.5, 11.6), (1.5, 3.0, 10.6)]
    for k, (a, b, l) in enumerate(T):
        R.kotak((0, 0, (a + b) / 2), (l, l, b - a), w, UKIRAN if k == 2 else BATU)
    R.kotak((0, 0, 5.4), (6.6, 6.6, 4.8), w, BATU, tirus=.96)
    R.kotak((0, 0, 5.2), (7.6, 3.4, 4.0), w, UKIRAN if r else BATU)
    R.kotak((0, 0, 5.2), (3.4, 7.6, 4.0), w, UKIRAN if r else BATU)
    # pintu dan relung menyala redup
    for s, (x, y) in enumerate(((0, -3.82), (3.82, 0), (0, 3.82), (-3.82, 0))):
        m = Matrix.Translation((x, y, 3.2)) @ Matrix.Rotation(s * math.pi / 2, 4, "Z")
        R.muka([m @ Vector(p) for p in ((-.8, -.03, 0), (.8, -.03, 0), (.8, -.03, 2.3), (0, -.03, 3.0), (-.8, -.03, 2.3))], NYALA, POLOS, .8)
        if r:
            for a in (-1.05, 1.05):
                R.muka([m @ Vector((a + q, -.12, h)) for q, h in ((-.22, 0), (.22, 0), (.22, 2.6), (-.22, 2.6))], PASIR_, UKIRAN, uv=[(0, 0), (.44, 0), (.44, 2.6), (0, 2.6)])
            R.muka([m @ Vector(p) for p in ((-1.4, -.16, 2.6), (1.4, -.16, 2.6), (.9, -.16, 3.7), (0, -.16, 4.1), (-.9, -.16, 3.7))], PASIR_, UKIRAN, uv=[(0, 0), (1.4, 0), (1.2, .6), (.7, .8), (.2, .6)])
    for k in range(5 if r else 2):
        n = 5 if r else 2
        h = 3.0 * (n - k) / n
        R.kotak((0, -5.6 - k * 2.4 / n, h / 2 - .4), (2.6, 2.4 / n + .1, h + .8), w, BATU)
    z = 7.8
    for k, (l, h) in enumerate(((7.6, 2.4), (5.4, 2.1), (3.4, 1.8))):
        R.kotak((0, 0, z + .25), (l + .7, l + .7, .5), w, BATU)
        R.kotak((0, 0, z + .5 + (h - .5) / 2), (l * .8, l * .8, h - .5), w, UKIRAN if r else BATU, tirus=.92)
        for x in (-1, 1):
            for y in (-1, 1):
                ratna(R, x * l * .46, y * l * .46, z + .5, .82 - k * .12, r)
        if r:
            for x, y in ((0, -1), (1, 0), (0, 1), (-1, 0)):
                ratna(R, x * l * .47, y * l * .47, z + .5, .62 - k * .1, r)
        z += h
    ratna(R, 0, 0, z, 1.75, r)
    return R


def tenun(r):
    """Kain tenun yang dijemur di palang bambu."""
    R = Rakit()
    for x in (-2.2, 2.2):
        R.tabung([(x, 0, -.4), (x * 1.02, 0, 4.4)], [.1, .07], 5 if r else 3, BAMBU)
    R.tabung([(-2.7, 0, 4.1), (2.7, 0, 4.1)], .07, 5 if r else 3, BAMBU)
    kain(R, -1.95, -.1, 0, .8, 4.1, campur(MERAH, NILA, .15), 3 if r else 1)
    kain(R, .15, 1.95, 0, 1.2, 4.1, campur(NILA, HITAM, .1), 3 if r else 1)
    return R


# ------------------------------------------------------------ Laut Segara: Bugis dan Bajo
def _rumah_panggung(R, r, pusat, w, d, z0, z1, za, dinding, warna_atap, hias=True):
    """Rumah panggung beratap pelana lurus; bubungan depan ke belakang."""
    x, y = pusat
    R.kotak((x, y, z0), (w + .5, d + .5, .26), KAYU_MUDA, KAYU, alas=True)
    R.kotak((x, y, (z0 + z1) / 2 + .1), (w, d, z1 - z0), dinding, KAYU)
    R.kotak((x, y, z0 + .45), (w + .12, d + .12, .5), campur(dinding, PUTIH, .7), POLOS)
    A = Pelana(d / 2 + .8, d / 2 + 1.15, w / 2 + 1.0, z1 - .35, za, pusat=(x, y, 0)).pasang(R, warna_atap, SISIK, 3 if r else 1, 2 if r else 1, .2)
    A.ujung(R, -.84, campur(dinding, PUTIH, .45), KAYU, 1)
    A.ujung(R, .84, campur(dinding, PUTIH, .45), KAYU, 1)
    if hias:
        # timpa' laja: papan bersusun di segitiga atap
        for k in range(3 if r else 1):
            a, b = .08 + k * .28, .30 + k * .28
            for s in (-1, 1):
                A.ujung(R, s * (.93 - k * .025), PUTIH if k % 2 else UKIR, POLOS, 1, .22, a, b)
        # ujung bubungan bersilang
        for s in (-1, 1):
            p = A.titik(s, 1)
            for a in (-1, 1):
                R.tabung([p + Vector((-a * .5, 0, -.45)), p + Vector((a * .75, 0, .95))], [.1, .05], 4 if r else 3, UKIR)
    f = y - d / 2 - .02
    bukaan(R, x, f, z0 + .15, 1.1, 1.9, 0, r, True)
    for a in (-w * .31, w * .31):
        bukaan(R, x + a, f, z0 + .95, .95, 1.0, 0, r)
    for k in (-.28, .05, .34) if r else (0,):
        bukaan(R, x + w / 2 + .02, y + d * k, z0 + .95, 1.0, 1.0, 1, r)
        bukaan(R, x - w / 2 - .02, y + d * k, z0 + .95, 1.0, 1.0, 3, r)
    return A


def bugis(r):
    R = Rakit()
    Y = (-5.4, -2.7, 0, 2.7, 5.4)
    kaki(R, (-2.8, 0, 2.8) if r else (-2.8, 2.8), Y if r else Y[::4], -.6, 2.5, .17, r)
    A = _rumah_panggung(R, r, (0, .4), 6.2, 11.0, 2.5, 5.3, 9.0, linear("#5e8f8a"), (linear("#94523a"), linear("#5a3026")))
    # lego-lego: serambi depan dengan tangga
    R.kotak((0, -6.6, 2.45), (3.8, 2.4, .22), KAYU_MUDA, KAYU, alas=True)
    kaki(R, (-1.7, 1.7), (-7.6,), -.6, 4.6, .12, r)
    Pelana(1.5, 1.5, 2.5, 4.4, 5.9, pusat=(0, -6.7, 0)).pasang(R, (linear("#94523a"), linear("#5a3026")), SISIK, 1, 1, .15).ujung(R, -.9, UKIR, UKIRAN, 1, .15)
    if r:
        tangga(R, -7.8, 2.5, 1.5, 1.9, 6)
        for a, b in (((-1.8, -7.7), (-.8, -7.7)), ((.8, -7.7), (1.8, -7.7)), ((-1.8, -7.7), (-1.8, -5.4)), ((1.8, -7.7), (1.8, -5.4))):
            for h in (3.0, 3.4):
                R.tabung([(*a, h), (*b, h)], .05, 3, PUTIH)
        lampion(R, 1.3, -7.6, 3.7)
    return R


def lambung(R, L, B, dek, naik, dalam, warna, r, pusat=(0, 0, 0), garis=None):
    """Lambung perahu: haluan di -y. `dek` tinggi bibir di tengah, `naik` kenaikan di kedua ujung."""
    n, m = (12, 4) if r else (6, 2)
    o = Vector(pusat)
    T = [-1 + 2 * i / n for i in range(n + 1)]
    badan = lambda t: B * max(.02, 1 - abs(t) ** (2.4 if t < 0 else 3.4))
    bibir = lambda t: dek + naik * (t * t if t < 0 else .75 * t * t)
    lunas = lambda t: -dalam + (dalam + dek * .55) * abs(t) ** 3.6
    for s in (-1, 1):
        G = [[R.bm.verts.new(o + Vector((s * badan(t) * (j / m) ** .55, t * L * (1 - .10 * (1 - j / m)), lunas(t) + (bibir(t) - lunas(t)) * (j / m) ** 1.3))) for j in range(m + 1)] for t in T]
        for i in range(n):
            for j in range(m):
                q = [G[i][j], G[i + 1][j], G[i + 1][j + 1], G[i][j + 1]]
                c = garis if garis and j == m - 1 else campur(warna, HITAM, .5 if j == 0 else .1)
                uv = [(T[i] * L, j), (T[i + 1] * L, j), (T[i + 1] * L, j + 1), (T[i] * L, j + 1)]
                if s < 0:
                    q, uv = q[::-1], uv[::-1]
                R.muka(q, c, KAYU, uv=uv, licin=True)
    for i in range(n):
        a, b = T[i], T[i + 1]
        q = [o + Vector((-badan(a), a * L, bibir(a) - .35)), o + Vector((badan(a), a * L, bibir(a) - .35)), o + Vector((badan(b), b * L, bibir(b) - .35)), o + Vector((-badan(b), b * L, bibir(b) - .35))]
        R.uv_kotak([R.muka(q, KAYU_MUDA, KAYU)])
    return bibir


def bajo(r):
    """Rumah Bajo di atas air: panggung bersama, titian, dan sampan."""
    R = Rakit()
    kaki(R, (-6.6, -2.2, 2.2, 6.6) if r else (-6.6, 6.6), (-4.6, 0, 4.6) if r else (-4.6, 4.6), -7.0, 1.7, .16, r)
    R.kotak((0, 0, 1.7), (14.4, 10.6, .26), campur(KAYU_MUDA, KAPUR, .4), KAYU, alas=True)
    a = (linear("#8a6a4c"), linear("#4e3a2a"))
    _rumah_panggung(R, r, (-3.6, 1.0), 4.8, 6.6, 1.9, 4.4, 7.0, linear("#d08a5c"), a, False)
    _rumah_panggung(R, r, (3.4, 1.4), 4.4, 5.8, 1.9, 4.2, 6.6, linear("#4fa6a0"), a, False)
    R.kotak((0, -8.6, 1.62), (1.7, 7.0, .18), campur(KAYU_MUDA, KAPUR, .4), KAYU, alas=True)
    kaki(R, (-.7, .7), (-7.6, -11.4) if r else (-11.4,), -7.0, 2.2, .11, r)
    if r:
        lambung(R, 3.1, .62, .55, .5, .25, linear("#e4d3a8"), False, (3.2, -8.2, 0), MERAH)
        lampion(R, .7, -11.4, 2.3)
        R.tabung([(-6.8, -4.6, 3.0), (-1.0, -4.9, 2.9)], .03, 3, KAYU_TUA)
        for k in range(4):
            x = -6.2 + k * 1.4
            q = [(x, -4.7, 2.2), (x + .9, -4.7, 2.2), (x + .9, -4.7, 2.95), (x, -4.7, 2.95)]
            for w in (q, q[::-1]):
                R.muka(w, (MERAH, PUTIH, KUNING, NILA)[k], POLOS)
    return R


def layar(R, p, kembung, r, warna=LAYAR_):
    """Layar dari empat sudut (bawah depan, bawah belakang, atas belakang, atas depan)."""
    n = 4 if r else 2
    a, b, c, d = (Vector(q) for q in p)
    f = lambda u, v: (a * (1 - u) + b * u) * (1 - v) + (d * (1 - u) + c * u) * v + Vector((kembung * math.sin(math.pi * u) ** .8 * math.sin(math.pi * min(1, v * .8 + .1)), 0, 0))
    for balik in (0, 1):
        G = [[R.bm.verts.new(f(i / n, j / n)) for j in range(n + 1)] for i in range(n + 1)]
        for i in range(n):
            for j in range(n):
                q = [G[i][j], G[i + 1][j], G[i + 1][j + 1], G[i][j + 1]]
                try:
                    R.muka(q[::-1] if balik else q, campur(warna, campur(warna, UKIR, .35), .5 * (j == 0) + .15 * (i % 2)), POLOS, licin=True)
                except ValueError:
                    pass


def pinisi(r):
    """Perahu pinisi: dua tiang, tujuh layar."""
    R = Rakit()
    bibir = lambung(R, 14.5, 3.5, 2.5, 2.6, 1.6, linear("#e9dfc8"), r, garis=linear("#2f6f78"))
    s = 6 if r else 3
    R.tabung([(0, -12.6, 4.9), (0, -21.0, 7.6)], [.22, .08], s, KAYU_TUA)
    # tiang depan dan belakang
    for y, h in ((-4.6, 23.5), (5.2, 20.0)):
        R.tabung([(0, y, 1.6), (0, y, h * .62), (0, y, h)], [.27, .22, .06], s, KAYU_MUDA, KAYU)
    # dua layar besar dengan bubungan miring, dua layar puncak
    layar(R, [(0, -4.3, 4.6), (0, 4.3, 4.9), (0, 3.2, 15.2), (0, -4.4, 12.6)], 1.3, r)
    layar(R, [(0, 5.5, 4.8), (0, 14.4, 5.6), (0, 12.6, 14.2), (0, 5.4, 11.4)], 1.2, r)
    layar(R, [(0, -4.4, 13.2), (0, 2.9, 15.7), (0, -4.3, 22.6), (0, -4.5, 22.6)], .8, r)
    layar(R, [(0, 5.4, 12.0), (0, 12.0, 14.7), (0, 5.5, 19.2), (0, 5.3, 19.2)], .7, r)
    # tiga cucur di haluan
    layar(R, [(0, -20.4, 7.6), (0, -13.2, 6.0), (0, -5.2, 21.0), (0, -5.4, 21.4)], .9, r)
    layar(R, [(0, -17.4, 6.7), (0, -10.4, 5.4), (0, -5.0, 17.4), (0, -5.2, 17.9)], .9, r)
    layar(R, [(0, -14.2, 5.8), (0, -7.6, 4.8), (0, -4.9, 13.6), (0, -5.1, 14.2)], .8, r)
    if r:
        for a, b in (((0, -4.4, 12.6), (0, 3.4, 15.4)), ((0, 5.3, 11.4), (0, 12.8, 14.4)), ((0, -4.4, 4.5), (0, 4.6, 4.8)), ((0, 5.4, 4.7), (0, 14.7, 5.5))):
            R.tabung([a, b], .1, 4, KAYU_MUDA)
        for a in (-1, 1):
            for y, h in ((-4.6, 15), (5.2, 13)):
                R.tabung([(a * 3.2, y + 1.4, 2.4), (0, y, h)], .035, 3, KAYU_TUA)
        # rumah kemudi
        R.kotak((0, 9.2, 3.9), (3.4, 4.4, 1.9), KAYU_MUDA, KAYU)
        R.kotak((0, 9.2, 4.95), (4.0, 5.0, .2), UKIR, POLOS, alas=True)
        bukaan(R, 1.72, 9.2, 3.5, 1.6, .8, 1, False)
        bukaan(R, -1.72, 9.2, 3.5, 1.6, .8, 3, False)
        bukaan(R, 0, 6.98, 3.2, 1.0, 1.3, 0, False)
    return R


# ------------------------------------------------------------ Himawan: pegunungan Papua
def honai(r):
    R = Rakit()
    n = 16 if r else 8
    R.tabung([(0, 0, -.6), (0, 0, 1.9)], [2.75, 2.75], n, campur(KAYU_TUA, KAYU_MUDA, .35), KAYU, ulang=17)
    P = [(3.65, 1.5), (3.62, 1.9), (3.25, 2.8), (2.5, 3.65), (1.45, 4.3), (.5, 4.65), (.12, 5.1)] if r else [(3.65, 1.5), (3.25, 2.8), (1.45, 4.3), (.05, 4.8)]
    R.tabung([(0, 0, z) for _, z in P], [a for a, _ in P], n, lambda t: campur(ALANG[1], ALANG[0], .2 + .8 * t), JERAMI, ulang=23)
    cincin(R, 3.65, 1.5, 2.7, 1.85, n, campur(ALANG[1], HITAM, .4))
    # satu pintu rendah, tanpa jendela
    R.kotak((0, -2.72, .55), (1.35, .3, 1.7), KAYU_TUA, KAYU)
    R.muka([(-.45, -2.9, -.1), (.45, -2.9, -.1), (.45, -2.9, 1.15), (-.45, -2.9, 1.15)], NYALA, POLOS, 1.0)
    if r:
        for x in (-.55, .55):
            R.kotak((x, -2.95, .55), (.16, .16, 1.5), KAYU_MUDA, KAYU)
    return R


def hunila(r):
    """Dapur bersama yang memanjang."""
    R = Rakit()
    R.kotak((0, 0, .6), (4.0, 11.4, 2.2), campur(KAYU_TUA, KAYU_MUDA, .4), KAYU)
    A = Pelana(6.3, 5.9, 2.9, 1.45, 3.7, cekung=.62).pasang(R, ALANG, JERAMI, 6 if r else 2, 4 if r else 2, .3, ALANG[1])
    for u in (-.93, .93):
        A.ujung(R, u, KAYU_TUA, KAYU, 3 if r else 2)
    for y in (-3.4, 0, 3.4) if r else (0,):
        R.muka([(2.03, y - .5, 0), (2.03, y + .5, 0), (2.03, y + .5, 1.3), (2.03, y - .5, 1.3)], NYALA, POLOS, 1.0)
    R.muka([(-.5, -5.74, 0), (.5, -5.74, 0), (.5, -5.74, 1.4), (-.5, -5.74, 1.4)], NYALA, POLOS, 1.0)
    return R


def pagar(r):
    R = Rakit()
    if r:
        for k in range(15):
            x = -3.0 + k * .43
            h = 1.75 + .28 * ((k * 7) % 5) / 5
            R.kotak((x, 0, h / 2 - .4), (.3, .16, h + .8), campur(KAYU_TUA, KAYU_MUDA, ((k * 3) % 4) / 4), KAYU, tirus=.55, putar=((k * 5) % 3 - 1) * .1)
        for z in (.6, 1.3):
            R.tabung([(-3.2, -.12, z), (3.2, -.12, z)], .06, 4, BAMBU)
    else:
        R.kotak((0, 0, .6), (6.3, .2, 2.6), campur(KAYU_TUA, KAYU_MUDA, .4), KAYU)
    Pelana(3.2, 3.2, .45, 1.65, 2.05, cekung=.7, arah=math.pi / 2).pasang(R, ALANG, JERAMI, 2 if r else 1, 1, .15)
    return R


def pandang(r):
    """Menara jaga dari kayu yang diikat."""
    R = Rakit()
    s = 5 if r else 3
    for k in range(4):
        a = k * math.pi / 2 + .78
        R.tabung([(1.7 * math.cos(a), 1.7 * math.sin(a), -.5), (.6 * math.cos(a), .6 * math.sin(a), 11.6)], [.16, .11], s, KAYU_TUA, KAYU)
    if r:
        for h in range(5):
            z, j = 1.6 + h * 2.1, 1.55 - h * .2
            for k in range(4):
                a, b = k * math.pi / 2 + .78, (k + 1) * math.pi / 2 + .78
                R.tabung([(j * math.cos(a), j * math.sin(a), z), ((j - .1) * math.cos(b), (j - .1) * math.sin(b), z + .9)], .06, 3, KAYU_MUDA)
    R.kotak((0, 0, 11.2), (2.4, 2.4, .25), KAYU_MUDA, KAYU, alas=True)
    P = [(1.75, 13.0), (1.2, 13.7), (.05, 14.5)]
    R.tabung([(0, 0, z) for _, z in P], [a for a, _ in P], 8 if r else 5, ALANG[0], JERAMI, ulang=9)
    cincin(R, 1.75, 13.0, .1, 13.4, 8 if r else 5, ALANG[1])
    for x in (-.95, .95):
        for y in (-.95, .95):
            R.tabung([(x, y, 11.2), (x, y, 13.3)], .06, 3, KAYU_TUA)
    return R


# ------------------------------------------------------------ Kawah Geni: Minangkabau dan Batak
def gadang(r):
    R = Rakit()
    n = 14 if r else 6
    kaki(R, (-9, -5.4, -1.8, 1.8, 5.4, 9) if r else (-9, 9), (-3.2, 0, 3.2) if r else (-3.2, 3.2), -.6, 2.5, .2, r)
    R.kotak((0, 0, 1.2), (18.4, 6.6, 1.9), HITAM, KAYU)
    R.kotak((0, 0, 2.5), (19.4, 7.6, .34), KUNING, UKIRAN, alas=True)
    R.kotak((0, 0, 4.6), (19.0, 7.2, 4.0), campur(MERAH, UKIR, .35), UKIRAN, tirus=1.07)
    R.kotak((0, 0, 6.55), (20.6, 8.0, .3), KUNING, POLOS)
    for x in (-8.0, -5.6, -3.2, 3.2, 5.6, 8.0) if r else (-5.6, 5.6):
        bukaan(R, x, -3.82, 3.5, 1.25, 1.7, 0, r)
        bukaan(R, x, 3.82, 3.5, 1.25, 1.7, 2, r)
    # dua lapis atap bergonjong
    a3 = lambda k, p: (lambda u: k * abs(u) ** p)
    A = Pelana(11.2, 11.9, 5.1, 6.4, 9.3, a3(5.0, 3.2), a3(1.0, 3), lambda u: 1 - .22 * abs(u) ** 3, 1.2, arah=math.pi / 2).pasang(R, IJUK, JERAMI, n, 3 if r else 1, .3, KUNING)
    B = Pelana(6.2, 7.0, 4.4, 7.7, 10.8, a3(4.4, 3.0), a3(.9, 3), lambda u: 1 - .22 * abs(u) ** 3, 1.2, arah=math.pi / 2).pasang(R, IJUK, JERAMI, n - 2, 3 if r else 1, .3, KUNING)
    for q, p in ((A, 1.5), (B, 1.4)):
        q.runcing(R, p, .24, sisi=5 if r else 3)
        for u in (-.9, .9):
            q.ujung(R, u, campur(MERAH, KUNING, .3), UKIRAN, 3 if r else 1)
    # serambi depan bergonjong sendiri
    C = Pelana(3.0, 3.6, 2.7, 5.9, 8.0, lambda u: 3.4 * max(0, -u) ** 2.4, lambda u: .7 * max(0, -u) ** 2, satu, 1.2, (0, -5.0, 0)).pasang(R, IJUK, JERAMI, 6 if r else 3, 3 if r else 1, .25, KUNING)
    C.ujung(R, -.86, campur(MERAH, KUNING, .3), UKIRAN, 3 if r else 1)
    a, b = C.titik(-.94, 1), C.titik(-1, 1)
    R.tabung([a, b, b + Vector((0, -.35, 1.3))], [.3, .22, .02], 5 if r else 3, EMAS)
    kaki(R, (-1.9, 1.9), (-7.4,), -.6, 6.2, .17, r, MERAH)
    R.kotak((0, -5.6, 2.4), (4.4, 3.8, .26), KAYU_MUDA, KAYU, alas=True)
    bukaan(R, 0, -3.84, 2.65, 1.8, 2.7, 0, r, True)
    if r:
        tangga(R, -7.5, 2.5, 2.2, 2.4, 6)
        for x in (-1.7, 1.7):
            lampion(R, x, -7.2, 5.0)
    return R


def marawa(r):
    """Bendera adat Minangkabau: kain panjang hitam, merah, kuning di tiang yang merunduk."""
    R = Rakit()
    for x, y, t in ((-1.6, 0, 10.4), (1.4, .5, 9.6)):
        n = 7 if r else 4
        P = [Vector((x + 1.9 * (i / n) ** 4, y, -.4 + t * (i / n) - .9 * (i / n) ** 5)) for i in range(n + 1)]
        R.tabung(P, [.1 - .06 * i / n for i in range(n + 1)], 4 if r else 3, BAMBU)
        for i in range(1, n):
            for k, w in enumerate((HITAM, MERAH, KUNING)):
                a, b = (P[j] + Vector((0, 0, -.05)) for j in (i, i + 1))
                l0, l1 = (.62 * (1 - .45 * j / n) for j in (i, i + 1))
                q = [a + Vector((k * l0, 0, 0)), a + Vector(((k + 1) * l0, 0, 0)), b + Vector(((k + 1) * l1, 0, 0)), b + Vector((k * l1, 0, 0))]
                R.muka(q, w)
                R.muka(q[::-1], w)
    return R


def rangkiang(r):
    """Lumbung padi di halaman rumah gadang."""
    R = Rakit()
    for x in (-1.0, 1.0):
        for y in (-.85, .85):
            R.kotak((x, y, -.1), (.6, .6, .9), BATU_, BATU, tirus=.7)
    kaki(R, (-1.0, 1.0), (-.85, .85), .2, 2.2, .14, r, MERAH)
    R.kotak((0, 0, 3.6), (2.5, 2.1, 2.9), campur(MERAH, UKIR, .3), UKIRAN, tirus=1.32, alas=True)
    a3 = lambda k: (lambda u: k * abs(u) ** 2.6)
    A = Pelana(2.5, 3.0, 2.1, 5.0, 6.9, a3(2.7), a3(.6), lambda u: 1 - .2 * abs(u) ** 3, 1.2, arah=math.pi / 2).pasang(R, IJUK, JERAMI, 8 if r else 4, 3 if r else 1, .2, KUNING)
    A.runcing(R, 1.0, .15, sisi=4 if r else 3)
    for u in (-.86, .86):
        A.ujung(R, u, KUNING, UKIRAN, 2 if r else 1)
    bukaan(R, 0, -1.36, 3.9, .7, .8, 0, False)
    return R


def bolon(r):
    """Rumah bolon Batak Toba: atap pelana curam, segitiga depannya condong ke luar."""
    R = Rakit()
    kaki(R, (-2.9, -1.0, 1.0, 2.9) if r else (-2.9, 2.9), (-4.4, -1.5, 1.5, 4.4) if r else (-4.4, 4.4), -.6, 2.3, .22, r)
    R.kotak((0, 0, 1.3), (6.0, 9.2, .3), KAYU_TUA, KAYU, alas=True)
    R.kotak((0, 0, 2.5), (7.0, 10.6, .7), MERAH, UKIRAN, tirus=1.03, alas=True)
    R.kotak((0, 0, 3.8), (6.6, 10.0, 2.2), campur(MERAH, HITAM, .25), UKIRAN, tirus=1.12)
    bub = lambda u: 2.5 * abs(u) ** 1.9 + (1.1 * u * u if u > 0 else 0)
    A = Pelana(6.1, 9.0, 4.5, 4.6, 9.6, bub, lambda u: .5 * u * u, lambda u: 1 - .1 * u * u, 1.35).pasang(R, IJUK, JERAMI, 12 if r else 6, 4 if r else 2, .35, UKIR)
    for u in (-.86, .86):
        A.ujung(R, u, campur(MERAH, PUTIH, .12), UKIRAN, 4 if r else 2, .35, 0, .96)
    # serambi kecil dan hiasan ulu paung di puncak
    R.kotak((0, -6.0, 5.2), (5.4, .9, .28), KUNING, UKIRAN, alas=True)
    for u in (-1, 1):
        p = A.titik(u, 1)
        tanduk(R, p.x, p.y, p.z - .1, 1.3, 4 if r else 3)
        if r:
            R.kotak(p + Vector((0, 0, .05)), (.5, .6, .8), MERAH, UKIRAN)
    bukaan(R, 0, -5.42, 2.95, 1.1, 1.6, 0, r)
    for x in (-2.3, 2.3):
        bukaan(R, x, -5.48, 3.4, .8, .9, 0, r)
    for y in (-2.6, 2.6):
        bukaan(R, 3.55, y, 3.3, 1.0, .9, 1, r)
        bukaan(R, -3.55, y, 3.3, 1.0, .9, 3, r)
    if r:
        tangga(R, -5.0, 2.2, 1.4, 1.8, 5)
    return R


# ------------------------------------------------------------ Langit Mega: Toraja dan Dayak
def _perahu_toraja(R, r, L, Lr, W, ze, zr, naik, warna):
    return Pelana(L, Lr, W, ze, zr, lambda u: naik * abs(u) ** 2.1, lambda u: naik * .55 * abs(u) ** 2.2, lambda u: 1 - .52 * abs(u) ** 1.7, .92).pasang(R, warna, JERAMI, 16 if r else 8, 4 if r else 2, .42, HITAM)


def tongkonan(r):
    R = Rakit()
    kaki(R, (-1.6, 0, 1.6) if r else (-1.6, 1.6), (-4.0, -1.35, 1.35, 4.0) if r else (-4.0, 4.0), -.6, 2.7, .24, r)
    R.kotak((0, 0, 2.7), (4.2, 9.6, .4), KUNING, UKIRAN, alas=True)
    R.kotak((0, 0, 4.4), (3.8, 9.0, 3.2), campur(MERAH, HITAM, .22), UKIRAN, tirus=1.06)
    A = _perahu_toraja(R, r, 6.6, 11.6, 3.2, 5.8, 8.6, 5.7, (linear("#7d4a38"), linear("#3a221b")))
    for u in (-.50, .50):
        A.ujung(R, u, campur(MERAH, KUNING, .18), UKIRAN, 4 if r else 2, .45)
    # tulak somba: tiang tinggi penopang ujung atap, tempat tanduk kerbau disusun
    for u in (-.80, .80):
        p = A.titik(u, 1, turun=.5)
        R.tabung([(0, p.y, -.6), (0, p.y, p.z)], [.24, .2], 6 if r else 4, KAYU_TUA, KAYU)
    y = A.titik(-.80, 1).y - .25
    for k in range(7 if r else 2):
        tanduk(R, 0, y, 1.6 + k * (.72 if r else 2.6), 1.25 - k * (.07 if r else .2), 4 if r else 3)
    if r:
        # kabongo: ukiran kepala kerbau di dinding depan
        R.kotak((0, -4.75, 5.0), (.7, .5, 1.1), HITAM, KAYU, tirus=1.35)
        tanduk(R, 0, -4.9, 5.55, 1.2)
        for s, x in ((1, 2.02), (3, -2.02)):
            bukaan(R, x, 0, 3.7, .9, 1.1, s, r)
        tangga(R, -4.6, 2.7, 1.2, 1.7, 5)
    bukaan(R, -.95, -4.62, 3.5, .7, 1.0, 0, False)
    bukaan(R, .95, -4.62, 3.5, .7, 1.0, 0, False)
    bukaan(R, 0, 4.68, 3.5, .8, 1.0, 2, False)
    return R


def alang(r):
    """Lumbung padi Toraja, berhadapan dengan tongkonan."""
    R = Rakit()
    kaki(R, (-1.15, 1.15), (-1.9, 0, 1.9) if r else (-1.9, 1.9), -.5, 3.6, .24, r, KAYU_MUDA)
    R.kotak((0, 0, 1.1), (3.0, 4.6, .24), KAYU_MUDA, KAYU, alas=True)
    R.kotak((0, 0, 4.4), (2.7, 4.3, 1.9), campur(MERAH, HITAM, .22), UKIRAN, tirus=1.08, alas=True)
    A = _perahu_toraja(R, r, 3.6, 6.7, 2.2, 5.2, 6.9, 3.4, (linear("#7d4a38"), linear("#3a221b")))
    for u in (-.52, .52):
        A.ujung(R, u, campur(MERAH, KUNING, .18), UKIRAN, 3 if r else 2, .4)
    bukaan(R, 0, -2.24, 4.1, .8, .9, 0, False)
    return R


def lamin(r):
    """Rumah panjang Dayak."""
    R = Rakit()
    X = (-13, -9.3, -5.6, -1.9, 1.9, 5.6, 9.3, 13)
    kaki(R, X if r else X[::7], (-3.6, 0, 3.6) if r else (-3.6, 3.6), -.6, 2.9, .24, r)
    R.kotak((0, -.6, 2.9), (28.4, 10.0, .32), KAYU_MUDA, KAYU, alas=True)
    R.kotak((0, .8, 4.4), (27.0, 6.4, 2.9), campur(HITAM, UKIR, .35), UKIRAN)
    for x in (-10.8, -6.5, 6.5, 10.8) if r else (-8, 8):
        bukaan(R, x, -2.42, 3.4, 1.3, 1.7, 0, r)
        bukaan(R, x, 4.02, 3.4, 1.3, 1.7, 2, r)
    bukaan(R, 0, -2.42, 3.1, 2.0, 2.4, 0, r, True)
    kaki(R, X if r else X[::7], (-5.2,), 2.9, 5.5, .16, r, KUNING)
    A = Pelana(14.6, 15.4, 6.3, 5.2, 9.4, lambda u: .9 * abs(u) ** 6, cekung=1.12, arah=math.pi / 2).pasang(R, SIRAP, SISIK, 10 if r else 4, 3 if r else 1, .25)
    for u in (-.93, .93):
        A.ujung(R, u, campur(PUTIH, KUNING, .3), UKIRAN, 2 if r else 1)
        # sulur ukir di ujung bubungan
        p = A.titik(u / .93, 1)
        d = 1 if u > 0 else -1
        R.tabung([p + Vector((d * a, 0, b)) for a, b in ((-.6, -.2), (.5, .5), (1.3, 1.5), (1.0, 2.5), (.2, 2.4), (.3, 1.7))], [.26, .24, .2, .16, .1, .04], 5 if r else 3, KUNING)
    if r:
        tangga(R, -5.6, 2.9, 1.8, 2.4, 6)
        for x in (-7.5, -2.5, 2.5, 7.5):
            lampion(R, x, -5.2, 4.2)
    return R


def enggang(r):
    """Tiang ukir Dayak dengan burung enggang di puncaknya."""
    R = Rakit()
    s = 8 if r else 5
    z, J = 0.0, []
    for h, j in ((-.6, .55), (1.4, .5), (1.6, .72), (2.0, .72), (2.2, .46), (4.4, .44), (4.6, .66), (5.1, .7), (5.3, .42), (7.4, .4), (7.6, .62), (8.1, .55), (8.4, .3)) if r else ((-.6, .55), (4.4, .5), (8.4, .32)):
        J.append((h, j))
    R.tabung([(0, 0, h) for h, _ in J], [j for _, j in J], s, lambda t: campur(MERAH, KUNING, .5 + .5 * math.sin(t * 19)), UKIRAN, ulang=3)
    # badan, leher, paruh bertanduk, ekor panjang belang
    R.tabung([(0, 1.6, 9.0), (0, .8, 9.2), (0, -.3, 9.7), (0, -1.0, 10.6), (0, -1.5, 11.2), (0, -2.0, 11.2)], [.25, .62, .66, .36, .40, .22], s, HITAM)
    R.tabung([(0, -1.75, 11.25), (0, -2.8, 11.15), (0, -3.7, 10.6)], [.27, .2, .03], s, lambda t: campur(KUNING, PUTIH, t))
    R.tabung([(0, -1.3, 11.6), (0, -2.0, 11.95), (0, -2.8, 11.95), (0, -3.1, 12.35)], [.12, .25, .2, .03], 5 if r else 3, lambda t: campur(MERAH, KUNING, t))
    for a, b, w in ((1.4, 3.0, PUTIH), (3.0, 3.8, HITAM), (3.8, 5.0, PUTIH)):
        R.kotak((0, (a + b) / 2, 8.95 - (a + b) * .06), (1.1, b - a, .1), w, POLOS, alas=True)
    # sayap terentang ke atas
    for x in (-1, 1):
        n = 4 if r else 2
        for k in range(n):
            t0, t1 = k / n, (k + 1) / n
            f = lambda t: Vector((x * (.4 + 3.4 * t), .3 + .5 * t, 9.8 + 2.3 * math.sin(t * 1.5)))
            g = lambda t: Vector((x * (.4 + 3.6 * t), 1.6 + .9 * t, 9.4 + 1.6 * math.sin(t * 1.5) - .5 * (1 - t)))
            q = [f(t0), f(t1), g(t1), g(t0)]
            w = campur(HITAM, PUTIH, .85 if k == n - 1 else 0)
            R.muka(q, w)
            R.muka(q[::-1], w)
    return R


# ------------------------------------------------------------ Arcapada: dunia wayang
UNGU = linear("#7d6c94")


def bentar(r):
    """Candi bentar yang pecah; bongkahnya masih melayang."""
    R = Rakit()
    T = [(-1.2, 1.0, 4.4, 3.4), (1.0, 1.4, 4.0, 3.0), (1.4, 4.2, 3.1, 2.3), (4.2, 4.6, 3.7, 2.8), (4.6, 6.9, 2.6, 2.0), (6.9, 7.3, 3.0, 2.4), (7.3, 9.1, 1.9, 1.6), (9.1, 9.4, 2.2, 1.8), (9.4, 11.0, 1.1, 1.0)]
    if not r:
        T = [(-1.2, 1.4, 4.4, 3.4), (1.4, 4.6, 3.2, 2.4), (4.6, 7.3, 2.7, 2.1), (7.3, 11.0, 1.6, 1.3)]
    for s in (-1, 1):
        for k, (a, b, w, d) in enumerate(T):
            pecah = s > 0 and a > 4.0
            g = Vector((.5 + (a - 4) * .42, (k % 3 - 1) * .5, .9 + (a - 4) * .34)) if pecah else Vector((0, 0, 0))
            R.kotak(Vector((s * (1.7 + w / 2), 0, (a + b) / 2)) + g, (w, d, b - a), campur(UNGU, BATU_, .35 * (k % 2)), UKIRAN if r and k % 2 == 0 and k else BATU, putar=.22 * (k % 3 - 1) if pecah else 0, alas=pecah)
        if s < 0:
            R.tabung([(-2.2, 0, 10.9), (-2.2, 0, 11.3), (-2.2, 0, 12.1)], [.34, .3, .02], 6 if r else 3, EMAS)
    # retakan yang bercahaya
    for a, b in (((1.7, 4.15), (4.7, 4.3)), ((-4.6, 2.4), (-2.2, 3.4)), ((-3.9, 5.2), (-2.0, 6.4))):
        for y, d in ((-1.22, 1), (1.22, -1)) if r else ((-1.22, 1),):
            q = [(a[0], y, a[1]), (b[0], y, b[1]), (b[0], y, b[1] + .16), (a[0], y, a[1] + .22)]
            R.muka(q[::d], NYALA, POLOS, .9)
    return R


GARIS_KAYON = [(2.3, 0), (2.6, .7), (4.9, 1.3), (6.8, 3.3), (7.5, 5.7), (7.1, 8.2), (5.7, 10.8), (3.9, 13.4), (2.3, 16.0), (1.1, 18.8), (.4, 21.2), (.05, 23.2)]


def gunungan(r):
    """Kayon: pohon hayat di atas gerbang, pembuka dan penutup lakon wayang."""
    R = Rakit()
    G = GARIS_KAYON if r else GARIS_KAYON[::2] + GARIS_KAYON[-1:]
    warna = lambda z: campur(campur(MERAH, HITAM, .35), campur(EMAS, MERAH, .3), halus(2, 21, z))
    for (x0, z0), (x1, z1) in zip(G, G[1:]):
        for s in (-1, 1):
            for y, b in ((-.3, s < 0), (.3, s > 0)):
                q = [(0, y, z0), (s * x0, y, z0), (s * x1, y, z1), (0, y, z1)]
                uv = [(0, z0), (x0, z0), (x1, z1), (0, z1)]
                c = [warna(z0), campur(warna(z0), HITAM, .35), campur(warna(z1), HITAM, .35), warna(z1)]
                if b:
                    q, uv, c = q[::-1], uv[::-1], c[::-1]
                R.muka(q, c, UKIRAN, uv=uv)
    for s in (-1, 1):
        for f in R.tabung([(s * x, 0, z) for x, z in G], .34 if r else .4, 4 if r else 3, EMAS):
            f[R.pijar] = .28
    def pijar(M, v):
        for f in M:
            f[R.pijar] = v
    for y in (-.42, .42):
        # batang dan dahan bersulur
        pijar(R.tabung([(0, y, 6.4), (0, y, 12), (0, y, 20.4)], [.34, .24, .05], 3, NYALA), .85)
        for k in range(6 if r else 3):
            z = 7.4 + k * (2.0 if r else 4.0)
            lebar = max(.8, 5.2 - k * (.78 if r else 1.55))
            for s in (-1, 1):
                n = 9 if r else 4
                P = []
                for i in range(n + 1):
                    t = i / n
                    a = t * 4.6
                    j = lebar * .42 * (1 - .72 * t)
                    P.append((s * (lebar * .55 * min(1, t * 2.2) + j * math.sin(a) * .8), y, z + .9 * min(1, t * 2) + j * (1 - math.cos(a)) * .55))
                pijar(R.tabung(P, [.17 - .13 * i / n for i in range(n + 1)], 3, NYALA), .75)
        # gerbang bertangga di kaki pohon
        d = 1 if y < 0 else -1
        for x0, x1, z0, z1, v in ((-1.5, 1.5, 2.2, 4.4, .9), (-2.2, 2.2, 4.6, 5.0, .6), (-1.6, 1.6, 5.2, 5.5, .6), (-.9, .9, 5.7, 6.0, .6), (-2.4, 2.4, 1.6, 1.9, .5)):
            R.muka([(x0, y, z0), (x1, y, z0), (x1 * .92, y, z1), (x0 * .92, y, z1)][::d], NYALA, POLOS, v)
        if r:
            for s in (-1, 1):
                pijar(R.tabung([(s * 3.4, y, 2.4), (s * 4.6, y, 3.4), (s * 5.4, y, 5.0), (s * 4.8, y, 6.2), (s * 4.0, y, 5.6), (s * 4.3, y, 4.9)], [.2, .2, .17, .13, .09, .04], 3, NYALA), .7)
    return R


def wayang(r):
    """Siluet ksatria bergaya wayang kulit, bukan tokoh tertentu."""
    R = Rakit()
    kepala = [(-1.75, 6.52), (-1.2, 6.42), (-1.0, 6.2), (-.78, 6.08), (-.3, 5.8), (.35, 5.8), (.75, 6.2), (1.35, 6.35), (1.95, 6.85), (2.2, 7.7), (1.95, 8.6), (1.3, 9.1), (.65, 8.95), (.4, 8.4), (.7, 8.0), (1.1, 8.2), (1.3, 7.9), (1.05, 7.45), (.4, 7.5), (-.35, 7.45), (-1.0, 7.15), (-1.3, 6.8)]
    dada = [(-1.5, 5.6), (-.5, 3.9), (.55, 3.9), (1.45, 5.7), (.35, 6.0), (-.3, 6.0)]
    kain_ = [(-.55, 4.0), (-1.35, 3.0), (-1.5, 1.9), (-.9, 1.3), (-.2, 1.9), (.5, 1.2), (1.4, .8), (2.6, .75), (3.6, 1.3), (3.9, 2.2), (3.4, 2.8), (2.9, 2.5), (3.15, 2.05), (2.7, 1.75), (2.2, 2.2), (2.3, 3.1), (1.6, 3.8), (.6, 4.05)]
    kaki1 = [(-1.3, 2.2), (-1.55, .5), (-2.5, .25), (-2.5, 0), (-.95, 0), (-.6, 1.8)]
    kaki2 = [(.3, 1.7), (.85, .45), (-.05, .25), (-.05, 0), (1.5, 0), (1.6, .5), (1.3, 1.4)]
    lengan1 = [(-1.55, 5.65), (-2.6, 4.3), (-3.3, 2.9), (-4.0, 2.2), (-3.4, 2.4), (-2.9, 2.9), (-2.1, 4.1), (-.95, 5.0)]
    lengan2 = [(1.35, 5.75), (2.55, 4.7), (2.2, 3.6), (1.2, 3.1), (1.7, 3.8), (1.95, 4.6), (1.0, 5.1)]
    for k, (P, w, y) in enumerate(((kepala, campur(UKIR, HITAM, .35), 0), (dada, campur(EMAS, UKIR, .5), 0), (kain_, campur(MERAH, HITAM, .3), .03), (kaki1, campur(UKIR, HITAM, .3), 0), (kaki2, campur(UKIR, HITAM, .4), .06), (lengan1, campur(EMAS, UKIR, .5), -.08), (lengan2, campur(EMAS, UKIR, .6), .1))):
        for t, d in ((-.07, -1), (.07, 1)):
            q = [(x, y + t, z) for x, z in P]
            R.muka(q[::d], w, UKIRAN, uv=[(x, z) for x, z in P][::d])
    # sisi depan harus menghadap -y: titik disusun berlawanan jarum jam bila dilihat dari depan
    hias = [((-1.0, 6.95), (.5, 7.3)), ((-.5, 4.0), (.55, 4.0)), ((-1.35, 5.35), (-.3, 5.8)), ((.35, 5.8), (1.3, 5.5)), ((-2.65, 4.15), (-2.25, 4.4)), ((1.95, 4.4), (2.5, 4.55)), ((-1.35, 2.3), (.4, 1.6)), ((.5, 3.4), (2.2, 3.0)), ((1.2, 7.5), (2.1, 7.3)), ((2.7, 1.1), (3.5, 1.8)), ((-1.5, .7), (-1.0, .75)), ((.95, .7), (1.5, .75)), ((.75, 8.7), (1.4, 8.8))]
    for (x0, z0), (x1, z1) in hias if r else hias[:4]:
        for y, d in ((-.2, 1), (.2, -1)):
            R.muka([(x0, y, z0 - .06), (x1, y, z1 - .06), (x1, y, z1 + .08), (x0, y, z0 + .08)][::d], NYALA, POLOS, .8)
    R.tabung([(0, 0, -1.4), (.05, 0, 3), (0, 0, 6.2)], [.12, .1, .04], 4 if r else 3, linear("#e6d3a0"))
    R.tabung([(-3.7, -.1, 2.4), (-3.3, -.12, -.6)], .035, 3, linear("#e6d3a0"))
    return R


def kelir(r):
    """Layar wayang dengan blencong menggantung di depannya."""
    R = Rakit()
    n, m = (12, 6) if r else (6, 3)
    X = [-16 + 32 * i / n for i in range(n + 1)]
    Z = [1.8 + 12.6 * j / m for j in range(m + 1)]
    for i in range(n):
        for j in range(m):
            q = [(X[i], 0, Z[j]), (X[i + 1], 0, Z[j]), (X[i + 1], 0, Z[j + 1]), (X[i], 0, Z[j + 1])]
            R.muka(q, PUTIH, POLOS, .5)
            R.muka(q[::-1], PUTIH, POLOS, .5)
    for z0, z1 in ((.9, 1.8), (14.4, 15.4)):
        R.kotak((0, 0, (z0 + z1) / 2), (32.6, .3, z1 - z0), MERAH, UKIRAN, alas=True)
    for x in (-16.4, 16.4):
        R.tabung([(x, 0, -.8), (x, 0, 16.2)], [.4, .3], 6 if r else 4, KAYU_TUA, KAYU)
        R.tabung([(x, 0, 16.1), (x, 0, 16.6), (x, 0, 17.6)], [.35, .45, .03], 6 if r else 3, EMAS)
    # gedebok pisang tempat wayang ditancapkan
    R.tabung([(-16.5, -1.0, .5), (16.5, -1.0, .5)], .55, 7 if r else 4, DAUN_, KAYU)
    # blencong berbentuk burung
    R.tabung([(0, -3.2, 15.2), (0, -3.2, 12.6)], .05, 3, KAYU_TUA)
    R.tabung([(0, 0, 15.2), (0, -3.4, 15.2)], .1, 4 if r else 3, KAYU_TUA)
    R.tabung([(0, -2.4, 12.0), (0, -3.2, 11.7), (0, -4.0, 12.1), (0, -4.3, 12.8), (0, -4.8, 12.6)], [.1, .55, .4, .22, .03], 6 if r else 4, EMAS)
    for s in (-1, 1):
        q = [(s * .3, -3.2, 12.0), (s * 2.3, -3.0, 13.4), (s * 1.9, -2.7, 12.5), (s * .3, -2.8, 11.8)]
        R.muka(q, EMAS)
        R.muka(q[::-1], EMAS)
    for f in R.tabung([(0, -3.2, 12.2), (0, -3.2, 12.8), (0, -3.2, 13.7)], [.35, .42, .02], 6 if r else 4, NYALA):
        f[R.pijar] = 1.0
    return R


DAFTAR = (penjor, umbul, meru, uma, uma_kecil, kubur, candi, tenun, bugis, bajo, pinisi, honai, hunila, pagar, pandang, gadang, rangkiang, marawa, bolon, tongkonan, alang, lamin, enggang, bentar, gunungan, wayang, kelir)

if __name__ == "__main__":
    bersih()
    isi = []
    for f in DAFTAR:
        nama = f.__name__
        for k in (0, 1):
            o = f(k == 0).jadi(f"{nama}_{k}", balik=False)
            b = pohon_bvh([o])
            d = urai(o, lambda P, N: celah(P, N, b, 5.0, 24 if k == 0 else 12, lantai=0.0) ** 0.9)
            if nama == "kelir":
                # kain paling terang di sekitar lampu, meredup ke tepi
                p = d["P"]
                j = np.hypot(p[:, 0] / 17, (p[:, 2] - 10.5) / 11)
                kena = np.abs(d["pijar"] - .5) < .02
                d["pijar"] = np.where(kena, np.clip(.78 - .62 * j, .10, .8), d["pijar"])
            isi.append(d)
    tulis("adat.sbm", isi)
    simpan("adat")
