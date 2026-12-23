"""Bara, naga pertama, beserta penunggangnya.

Titik ditulis dalam sumbu game (x kanan, y atas, z depan) lalu dipindah ke sumbu Blender oleh `B()`.
Semua tabung memakai uv setengah lingkar yang dicerminkan, jadi tidak ada sambungan yang terlihat.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from umum import *

T_ = 1024
KULIT, SAYAP, MATA, KAIN = 0, 1, 2, 3
# kotak di atlas: x, y, lebar, tinggi (piksel)
R_BADAN, R_KEPALA, R_KAKI, R_TANDUK, R_POLOS, R_SAYAP = (0, 0, 1024, 256), (0, 256, 512, 256), (512, 256, 320, 256), (832, 256, 96, 256), (928, 256, 96, 256), (0, 512, 1024, 512)

PUNGGUNG, BADAN, SISI, PERUT = linear("#4a1512"), linear("#b8341a"), linear("#e2602a"), linear("#f6c877")
TANDUK, UJUNG, JARI = linear("#2e1c1a"), linear("#ff9a3c"), linear("#6e2014")
PUTIH = (1, 1, 1)


def V(x, y, z):
    return Vector((x, y, z))


def B(p):
    return Vector((p[0], -p[2], p[1]))


def lerp(a, b, t):
    return a + (b - a) * t


def uv_(kotak, u, v):
    x, y, w, h = kotak
    m = 3
    return ((x + m + min(1, max(0, u)) * (w - 2 * m)) / T_, (y + m + min(1, max(0, v)) * (h - 2 * m)) / T_)


POLOS_UV = uv_(R_POLOS, .5, .5)

# ------------------------------------------------------------ rangka
SB = V(.78, .78, 1.55)
SE = V(2.95, .98, .35)
SW = V(5.7, 1.02, 1.95)
SF = [V(11.6, .8, .5), V(10.2, .78, -3.1), V(7.5, .74, -5.0), V(4.7, .7, -5.4)]
SH = V(.62, .3, -2.9)
N = [V(0, .35, 2.5), V(0, .78, 3.35), V(0, 1.26, 4.12), V(0, 1.72, 4.8), V(0, 2.1, 5.45), V(0, 2.32, 6.12)]
EK = []
_z, _y = -2.7, -.02
for _i in range(10):
    EK.append(V(0, _y, _z))
    _z -= 1.18 - _i * .045
    _y -= .05
LEKUK = [.2, .22, .22]

# ------------------------------------------------------------ parameter tubuh (nilai Bara; skrip tubuh lain menimpanya lalu `susun()`)
DUDUK_P = V(0, 1.30, 2.32)
# kaki: tulang atas, tengah, bawah, tapak, jari-jari, ada jaring atau tidak
KAKI_D = [(.78, -.45, 1.75), (1.12, -1.4, 1.2), (1.08, -2.42, 1.75), V(1.12, -2.92, 1.95), .36, True]
KAKI_B = [(.72, -.35, -1.75), (1.12, -1.45, -1.05), (1.05, -2.25, -2.15), V(1.1, -2.92, -1.85), .5, True]
BATAS = [.35, 1.2, 2.4, 3.5, 5.1, 5.7]  # peralihan bobot otot lengan sayap menurut |x|
UVW_ = [12.2, -6.2, 8.6]                # lebar, z awal, rentang z atlas sayap
TEBAL, TEBAL_J, KEDUT = 1.0, 1.0, 1.5   # tebal lengan, tebal jari sayap, lengkung tepi dalam
KS, TK = 1.0, 1.0                       # besar kepala, panjang tanduk
DURI_H, EKS = 1.0, 1.0                  # tinggi duri, bilah ekor
LOWONG = (1.75, 2.95)                   # punggung tanpa duri
DY, TALI, KP = 0.0, .27, 1.0            # penunggang: geser pelana, pusat sabuk, lebar kangkang
RING, SISI_B, NDURI = (54, 26), (18, 10), (34, 16)
MOTIF = "parang"
HIAS = []                               # fungsi(R, q) tambahan khas tubuh


def titik_jari(i, r):
    p = SW.lerp(SF[i], r)
    return p + V(0, math.sin(r * math.pi) * .22, math.sin(r * math.pi) * (.55 - i * .2))


def cermin(p, s):
    return V(p[0] * s, p[1], p[2])


TULANG, NO = [], {}


def tulang(nama, induk, p):
    NO[nama] = len(TULANG)
    TULANG.append((nama, NO[induk] if induk else -1, V(*p)))


def susun():
    """Bangun rangka dan sumbu badan dari parameter di atas."""
    global DUDUK, POS, RANTAI, TENGAH, SUMBU, GARIS, PANJANG, JARI_TENGAH
    TULANG.clear()
    NO.clear()
    _rangka()
    POS = {n: p for n, _, p in TULANG}
    RANTAI = [(f"tail{i}", EK[i + 1].z, EK[i].z) for i in range(8, -1, -1)] + [("hip", EK[0].z, -.2), ("chest", -.2, N[0].z)] + [(f"neck{i}", N[i].z, N[i + 1].z) for i in range(5)] + [("head", N[5].z, N[5].z + 1)]
    TENGAH = [(a + b) / 2 for _, a, b in RANTAI]
    SUMBU = [EK[9]] + EK[8::-1] + [V(0, 0, -1), V(0, .1, .6), V(0, .16, 1.7)] + N + [N[5] + V(0, .06, .35)]
    GARIS = lengkung(SUMBU, 400)
    PANJANG = [0.0]
    for a, b in zip(GARIS, GARIS[1:]):
        PANJANG.append(PANJANG[-1] + (b - a).length)
    JARI_TENGAH = [sum(profil(p.z)) / 3 for p in GARIS]
    DUDUK = V(*DUDUK_P)


def _rangka():
    tulang("root", None, (0, 0, 0))
    tulang("hip", "root", (0, 0, -1))
    tulang("chest", "root", (0, .1, .6))
    for i in range(5):
        tulang(f"neck{i}", f"neck{i - 1}" if i else "chest", N[i])
    tulang("head", "neck4", N[5])
    tulang("jaw", "head", N[5] + V(0, -.14, .3))
    for i in range(9):
        tulang(f"tail{i}", f"tail{i - 1}" if i else "hip", EK[i])
    for s, n in ((1, "L"), (-1, "R")):
        m = lambda p: cermin(p, s)
        tulang("sh" + n, "chest", m(SB))
        tulang("el" + n, "sh" + n, m(SE))
        tulang("wr" + n, "el" + n, m(SW))
        for i in range(4):
            tulang(f"f{i}{n}", "wr" + n, m(SW))
            tulang(f"g{i}{n}", f"f{i}{n}", m(titik_jari(i, .5)))
        tulang("fa" + n, "chest", m(KAKI_D[0]))
        tulang("fb" + n, "fa" + n, m(KAKI_D[1]))
        tulang("fc" + n, "fb" + n, m(KAKI_D[2]))
        tulang("ha" + n, "hip", m(KAKI_B[0]))
        tulang("hb" + n, "ha" + n, m(KAKI_B[1]))
        tulang("hc" + n, "hb" + n, m(KAKI_B[2]))
    DUDUK = V(*DUDUK_P)
    tulang("rider", "chest", DUDUK)
    tulang("rkep", "rider", DUDUK + V(0, .98, .06))
    for i in range(6):
        tulang(f"sel{i}", f"sel{i - 1}" if i else "rider", DUDUK + V(0, .90 - .02 * i, -.12 - .42 * i))


# ------------------------------------------------------------ perakit
class Naga(Rakit):
    def __init__(self):
        super().__init__()
        self.dl = self.bm.verts.layers.deform.verify()

    def titik(self, p, bobot):
        v = self.bm.verts.new(B(p))
        jumlah = {}
        for n, w in bobot:
            if w > .004:
                jumlah[NO[n]] = jumlah.get(NO[n], 0) + w
        empat = sorted(jumlah.items(), key=lambda q: -q[1])[:4]
        total = sum(w for _, w in empat)
        for n, w in empat:
            v[self.dl][n] = w / total
        return v

    def tabung_(self, P, jari, sisi, uvf, bobot, warna=PUTIH, bentuk=None, atas=(0, 1, 0), bahan=KULIT, tutup=False):
        """`jari(i,t)` -> (samping, tegak), `uvf(t, h)` dengan h 0 di bawah dan 1 di atas, `bobot(i,t,p)` -> [(tulang, w)]."""
        lalu, n, M = None, len(P), []
        for i, p in enumerate(P):
            t = i / (n - 1)
            arah = (P[min(i + 1, n - 1)] - P[max(i - 1, 0)]).normalized()
            samping = V(*atas).cross(arah).normalized()
            tegak = arah.cross(samping)
            r = jari(i, t)
            b = bobot(i, t, p)
            ring = []
            for k in range(sisi):
                a = -math.pi / 2 + k / sisi * math.tau
                m = bentuk(a, t, i) if bentuk else 1
                q = p + samping * math.cos(a) * r[0] * m + tegak * math.sin(a) * r[1] * m
                h = k / sisi * 2
                h = 2 - h if h > 1 else h
                w = warna(i, t, a) if callable(warna) else warna
                ring.append((self.titik(q, b), uvf(t, h), w))
            if lalu:
                for k in range(sisi):
                    c = [lalu[k], lalu[(k + 1) % sisi], ring[(k + 1) % sisi], ring[k]]
                    M.append(self.muka([x[0] for x in c], [x[2] for x in c], bahan, uv=[x[1] for x in c], licin=True))
            lalu = ring
        if tutup:
            M.append(self.muka([x[0] for x in lalu], [x[2] for x in lalu], bahan, uv=[x[1] for x in lalu], licin=True))
        return M

    def kisi(self, f, nu, nv, balik, uvf, bobot, bahan, warna=PUTIH, kembung=None):
        G_ = []
        for j in range(nv + 1):
            for i in range(nu + 1):
                u, v = i / nu, j / nv
                p = f(u, v)
                G_.append((self.titik(p, bobot(u, v, p)), uvf(u, v, p), u, v))
        for j in range(nv):
            for i in range(nu):
                a = j * (nu + 1) + i
                q = [G_[a], G_[a + 1], G_[a + nu + 2], G_[a + nu + 1]]
                if balik:
                    q = q[::-1]
                self.muka([x[0] for x in q], warna, bahan, uv=[x[1] for x in q], licin=True)
        if kembung:
            for v_, _, u, v in G_:
                self.kembung[v_] = kembung(u, v)

    kembung = {}

    def bola(self, pusat, jari, bobot, warna, bahan=KULIT, n=(10, 7), uvf=None, bentuk=None):
        for f in self.tabung_([pusat + V(0, 0, 0)] * 0 or [pusat + V(0, -math.cos(math.pi * j / n[1]) * jari[1], 0) for j in range(n[1] + 1)],
                              lambda i, t: (max(.002, math.sin(math.pi * t)) * jari[0], max(.002, math.sin(math.pi * t)) * jari[2]), n[0],
                              lambda t, h: POLOS_UV, lambda i, t, p: bobot, warna, atas=(0, 0, 1), bahan=bahan):
            if uvf:
                for l in f.loops:
                    q = l.vert.co
                    l[self.uv].uv = uvf(V(q.x, q.z, -q.y))


def lengkung(P, n, pusat=.5):
    """Catmull-Rom sentripetal melewati semua titik."""
    P = [V(*p) for p in P]
    P = [P[0] * 2 - P[1]] + P + [P[-1] * 2 - P[-2]]
    halus_, seg = [], len(P) - 3
    for i in range(n):
        x = i / (n - 1) * seg
        k = min(seg - 1, int(x))
        u = x - k
        p0, p1, p2, p3 = P[k:k + 4]
        t0 = 0
        t1 = t0 + max(1e-4, (p1 - p0).length) ** pusat
        t2 = t1 + max(1e-4, (p2 - p1).length) ** pusat
        t3 = t2 + max(1e-4, (p3 - p2).length) ** pusat
        t = lerp(t1, t2, u)
        a1 = p0 * ((t1 - t) / (t1 - t0)) + p1 * ((t - t0) / (t1 - t0))
        a2 = p1 * ((t2 - t) / (t2 - t1)) + p2 * ((t - t1) / (t2 - t1))
        a3 = p2 * ((t3 - t) / (t3 - t2)) + p3 * ((t - t2) / (t3 - t2))
        b1 = a1 * ((t2 - t) / (t2 - t0)) + a2 * ((t - t0) / (t2 - t0))
        b2 = a2 * ((t3 - t) / (t3 - t1)) + a3 * ((t - t1) / (t3 - t1))
        halus_.append(b1 * ((t2 - t) / (t2 - t1)) + b2 * ((t - t1) / (t2 - t1)))
    return halus_


def g2(x, c, w):
    return math.exp(-((x - c) / w) ** 2)


# ------------------------------------------------------------ badan
PROFIL = [(-12.6, .05, .05, .05), (-10.5, .13, .14, .12), (-8, .24, .27, .22), (-6, .36, .40, .34), (-4.3, .52, .56, .50), (-3, .72, .78, .72), (-1.9, .92, .98, .94),
          (-.6, .84, .96, .90), (.8, 1.10, 1.14, 1.26), (1.9, 1.12, 1.18, 1.32), (2.7, .84, .98, 1.02), (3.6, .58, .70, .66), (4.8, .46, .54, .49), (5.7, .42, .47, .43), (6.35, .43, .42, .40)]


def profil(z):
    i = 0
    while i < len(PROFIL) - 2 and z > PROFIL[i + 1][0]:
        i += 1
    a, b, c, d = PROFIL[max(0, i - 1)], PROFIL[i], PROFIL[i + 1], PROFIL[min(len(PROFIL) - 1, i + 2)]
    t = min(1, max(0, (z - b[0]) / (c[0] - b[0])))
    r = []
    for q in (1, 2, 3):
        m1 = (c[q] - a[q]) * (c[0] - b[0]) / (c[0] - a[0])
        m2 = (d[q] - b[q]) * (c[0] - b[0]) / (d[0] - b[0])
        r.append((2 * t ** 3 - 3 * t ** 2 + 1) * b[q] + (t ** 3 - 2 * t ** 2 + t) * m1 + (-2 * t ** 3 + 3 * t ** 2) * c[q] + (t ** 3 - t ** 2) * m2)
    return r


def bobot_badan(z):
    if z <= TENGAH[0]:
        return [(RANTAI[0][0], 1)]
    for i in range(len(TENGAH) - 1):
        if z < TENGAH[i + 1]:
            t = halus(0, 1, (z - TENGAH[i]) / (TENGAH[i + 1] - TENGAH[i]))
            return [(RANTAI[i][0], 1 - t), (RANTAI[i + 1][0], t)]
    return [("head", 1)]


def badan(R, ring, sisi):
    # cincin lebih rapat di badan dan leher daripada di ekor
    padat = [0.0]
    for a, b in zip(GARIS, GARIS[1:]):
        padat.append(padat[-1] + (b - a).length * (.55 + 1.0 * halus(-5, -1, a.z)))
    P, S = [], []
    for i in range(ring):
        x, k = i / (ring - 1) * padat[-1], 0
        while k < len(padat) - 2 and padat[k + 1] < x:
            k += 1
        f = (x - padat[k]) / (padat[k + 1] - padat[k])
        P.append(GARIS[k].lerp(GARIS[k + 1], f))
        S.append(lerp(PANJANG[k], PANJANG[k + 1], f) / PANJANG[-1])

    def bentuk(a, t, i):
        z, s, c = P[i].z, math.sin(a), abs(math.cos(a))
        w = math.atan2(s, c)
        r = profil(z)
        m = 1 + (r[2] / r[1] - 1) * s * s if s < 0 else 1
        m *= 1 - .07 * max(0, -s) ** 3
        # bubung punggung, otot bahu, paha, dan cekung rusuk
        m += .07 * g2(a, math.pi / 2, .24) + .15 * g2(z, 1.55, .85) * g2(w, .65, .45) + .13 * g2(z, -1.8, .8) * g2(w, -.35, .5) - .06 * g2(z, -.35, .6) * g2(w, -.1, .5) + .06 * g2(z, 2.2, .7) * g2(w, -.75, .4)
        return m
    R.tabung_(P, lambda i, t: profil(P[i].z)[:2], sisi, lambda t, h: uv_(R_BADAN, S[round(t * (ring - 1))], h), lambda i, t, p: bobot_badan(p.z), bentuk=bentuk)


# ------------------------------------------------------------ kepala
KEPALA = [(-.35, .42, .42, .40, .03), (.0, .50, .49, .40, .08), (.22, .55, .52, .35, .10), (.45, .57, .51, .29, .10), (.68, .55, .45, .245, .08), (.90, .48, .37, .205, .04), (1.15, .385, .31, .16, 0),
          (1.45, .325, .265, .13, -.045), (1.75, .295, .25, .12, -.075), (2.02, .285, .262, .12, -.09), (2.24, .25, .24, .11, -.11), (2.40, .17, .165, .09, -.125), (2.48, .075, .075, .055, -.13), (2.50, .003, .003, .003, -.13)]
PK = lambda x, y, z: N[5] + V(x, y, z)


def tanduk_(R, P, r, n, sisi, pangkal="head", pipih=1.0):
    for s in (1, -1):
        if TK != 1:
            P = [tuple(P[0][k] + (p[k] - P[0][k]) * TK for k in range(3)) for p in P]
        Q = lengkung([PK(p[0] * s, p[1], p[2]) for p in P], n)
        R.tabung_(Q, lambda i, t: ((r * (1 - t) ** .8 + .006) * pipih, r * (1 - t) ** .8 + .006), sisi, lambda t, h: uv_(R_TANDUK, h, t), lambda i, t, p: [(pangkal, 1)], atas=(0, .3, 1))


def kepala(R, q):
    b = lambda i, t, p: [("head", 1)]
    ring = KEPALA if q else KEPALA[::2] + [KEPALA[-1]]

    def bentuk(a, t, i):
        z, s = ring[i][0], math.sin(a)
        c = abs(math.cos(a))
        w = math.atan2(s, c)
        m = 1 + (ring[i][3] / ring[i][2] - 1) * s * s if s < 0 else 1
        m += .24 * g2(z, 2.05, .16) * g2(w, 1.02, .30)                       # gundukan lubang hidung
        m -= .17 * g2(z, .78, .22) * g2(w, .40, .26)                         # rongga mata
        m += .11 * g2(z, .22, .28) * g2(w, .0, .4)                           # tulang pipi
        m += .07 * g2(z, 1.45, .4) * g2(w, 1.45, .25)                        # gigir moncong
        m += .06 * g2(w, -.42, .14) * halus(.7, 1.2, z) * (1 - halus(2.2, 2.45, z))  # bibir atas
        return m
    R.tabung_([PK(0, k[4], k[0]) for k in ring], lambda i, t: (ring[i][1], ring[i][2]), 20 if q else 10, lambda t, h: uv_(R_KEPALA, (ring[round(t * (len(ring) - 1))][0] + .35) / 2.85, h), b, bentuk=bentuk)
    # rahang bawah; langit mulut merah tua
    J = [(.10, .41, .10, .23), (.45, .43, .06, .25), (.80, .355, .045, .22), (1.15, .30, .04, .18), (1.6, .255, .04, .15), (1.98, .235, .04, .155), (2.2, .16, .04, .11), (2.31, .06, .03, .05), (2.33, .002, .002, .002)]
    J = J if q else J[::2]
    R.tabung_([PK(0, -.2 - .012 * i, k[0]) for i, k in enumerate(J)], lambda i, t: (J[i][1], J[i][2]), 14 if q else 8,
              lambda t, h: uv_(R_KEPALA, (J[round(t * (len(J) - 1))][0] + .35) / 2.85, h * .30) if h < .6 else POLOS_UV, lambda i, t, p: [("jaw", 1)],
              warna=lambda i, t, a: linear("#7a1f28") if math.sin(a) > .25 else PUTIH,
              bentuk=lambda a, t, i: 1 + (J[i][3] / J[i][2] - 1) * math.sin(a) ** 2 if math.sin(a) < 0 else 1)
    polos = lambda t, h: POLOS_UV
    gading = linear("#fff1d6")
    if q:
        for s in (1, -1):
            for i in range(8):
                z = .82 + i * .205
                x = (.405 - i * .022) * s
                taring = i in (1, 6)
                p = PK(x, -.10 - .012 * i, z)
                R.tabung_([p, p + V(-.012 * s, -.24 if taring else -.13, .02)], lambda i, t: ((.052, .05)[taring is False] * (1 - t) + .002,) * 2, 4, polos, b, warna=gading, atas=(0, 0, 1))
                if i < 7:
                    p = PK(x * .82, -.23 - .01 * i, z + .1)
                    R.tabung_([p, p + V(0, .20 if i == 5 else .11, .01)], lambda i, t: (.042 * (1 - t) + .002,) * 2, 4, polos, lambda i, t, p: [("jaw", 1)], warna=gading, atas=(0, 0, 1))
        # lidah
        R.tabung_(lengkung([PK(0, -.20, .4), PK(0, -.17, 1.0), PK(0, -.20, 1.7), PK(0, -.16, 2.05)], 6), lambda i, t: (.16 * (1 - t * .75), .045 * (1 - t * .5)), 6, polos, lambda i, t, p: [("jaw", 1)], warna=linear("#c4384a"))
        # sungut pendek di dagu
        for s in (1, -1):
            R.tabung_(lengkung([PK(.12 * s, -.40, 1.9), PK(.17 * s, -.62, 1.75), PK(.2 * s, -.72, 1.45)], 5), lambda i, t: (.05 * (1 - t) + .004,) * 2, 5, lambda t, h: uv_(R_TANDUK, h, .4 + t * .6), lambda i, t, p: [("jaw", 1)], atas=(1, 0, 0))
    # alis
    for s in (1, -1):
        Q = lengkung([PK(.17 * s, .24, 1.42), PK(.39 * s, .345, 1.02), PK(.555 * s, .43, .55), PK(.63 * s, .56, -.05), PK(.69 * s, .76, -.52)], 10 if q else 5)
        R.tabung_(Q, lambda i, t: (lambda r: (r, r * .85))(.17 * math.sin(min(1, t * 1.6 + .25) * math.pi / 2) * (1 - t * .75) + .012), 6 if q else 4, lambda t, h: uv_(R_TANDUK, h, .15 + .85 * t), b)
        # mata: pola iris digambar shader dari uv lokal
        c = PK(.435 * s, .235, .80)
        R.bola(c, (.115, .155, .175), [("head", 1)], PUTIH, MATA, (10, 6) if q else (6, 4), uvf=lambda p, c=c: ((p.z - c.z) / .175, (p.y - c.y) / .155))
        # telinga sirip
        tulang_ = [(.50, .10, -.05), (1.02, .62, -.62), (1.16, .24, -.92), (.98, -.12, -.88), (.50, -.12, -.10)]
        pusat = PK(.46 * s, .02, .05)
        for a, d in zip(tulang_, tulang_[1:]):
            v = [pusat, PK(a[0] * s, a[1], a[2]), PK(((a[0] + d[0]) / 2 - .10) * s, (a[1] + d[1]) / 2, (a[2] + d[2]) / 2 + .10), PK(d[0] * s, d[1], d[2])]
            if s < 0:
                v = v[::-1]
            R.muka([R.titik(p, [("head", 1)]) for p in v], PUTIH, SAYAP, uv=[uv_(R_SAYAP, .72 + (abs(p.x) - .4) * .12, .35 + (p.y - 2) * .10) for p in v], licin=False)
    nt = 12 if q else 6
    tanduk_(R, [(.30, .42, .10), (.56, .80, -.75), (.76, .92, -1.7), (.60, 1.34, -2.7)], .205, nt, 8 if q else 5)
    tanduk_(R, [(.46, .28, -.02), (.82, .38, -.62), (1.04, .30, -1.38)], .125, 8 if q else 4, 6 if q else 4)
    if q:
        tanduk_(R, [(.50, -.08, .12), (.76, -.22, -.40), (.90, -.16, -.92)], .095, 6, 5)
        tanduk_(R, [(.34, -.30, .45), (.46, -.52, .16), (.50, -.60, -.18)], .065, 5, 4, "jaw")
        tanduk_(R, [(.10, .36, 1.32), (.10, .50, 1.18), (.09, .56, .98)], .05, 4, 4)


def duri(R, n):
    for i in range(n):
        t = i / (n - 1)
        x = (.955 - t * .92) * PANJANG[-1]
        k = max(0, next((k for k, l in enumerate(PANJANG) if l > x), len(GARIS) - 1) - 1)
        p = GARIS[k]
        if LOWONG[0] < p.z < LOWONG[1]:
            continue  # tempat duduk penunggang
        r = profil(p.z)
        h = (.30 + .42 * math.sin(min(1, t * 1.25 + .1) * math.pi) ** 1.2) * (1 - .55 * g2(p.z, 1.3, .8)) * (.76 if i % 2 else 1) * DURI_H
        d = V(p.x, p.y + r[1] * 1.05 - .07, p.z)
        w = .05 + h * .10
        b = bobot_badan(p.z)
        a, c, u = d + V(0, 0, h * .55), d + V(0, 0, -h * .55), d + V(0, h, -h * .95)
        tengah = d + V(0, h * .52, -h * .32)
        for s in (1, -1):
            q = [a, d + V(w * s, 0, 0), tengah + V(w * .45 * s, 0, 0), u, c]
            uv = [uv_(R_TANDUK, *e) for e in ((.1, .05), (.5, .0), (.5, .5), (.5, 1), (.9, .05))]
            for f in ((0, 1, 2), (0, 2, 3), (1, 4, 2), (2, 4, 3)):
                f = f if s < 0 else f[::-1]
                R.muka([R.titik(q[j], b) for j in f], PUTIH, KULIT, uv=[uv[j] for j in f])


def kaki(R, a, b, c, tapak, r, q, induk):
    for s, n in ((1, "L"), (-1, "R")):
        A_, B_, C_, F = POS[a + n], POS[b + n], POS[c + n], cermin(tapak, s)
        P = lengkung([A_ + V(-.18 * s, .28, 0), A_.lerp(B_, .35), B_, B_.lerp(C_, .5), C_, C_.lerp(F, .6), F], 14 if q else 8)
        J = [r * k for k in (1.15, 1.14, .74, .58, .43, .40, .46)]

        def jari(i, t):
            f = t * 6
            j = min(5, int(f))
            x = lerp(J[j], J[j + 1], halus(0, 1, f - j))
            return x * .86, x * 1.1

        def bobot(i, t, p):
            if t < .12:
                return [(induk, .5 - t * 4), (a + n, .5 + t * 4)]
            x = t * 6
            s1, s2 = halus(1.6, 2.4, x), halus(3.6, 4.4, x)
            return [(b + n, 1 - s2), (c + n, s2)] if s2 > 0 else [(a + n, 1 - s1), (b + n, s1)]
        R.tabung_(P, jari, 8 if q else 5, lambda t, h: uv_(R_KAKI, t, h), bobot, atas=(0, 0, 1))
        for x in (-1, 0, 1, 2):
            e = F + (V(0, .02, -.5) if x == 2 else V(x * .27, -.02, .64 - abs(x) * .1))
            R.tabung_(lengkung([F, F.lerp(e, .55) + V(0, .15, 0), e], 5 if q else 3), lambda i, t: ((.15 if t < .55 else .15 * (1 - (t - .55) / .45) + .006),) * 2, 5 if q else 3,
                      lambda t, h: uv_(R_KAKI, .8 + t * .3, h) if t < .5 else uv_(R_TANDUK, h, t), lambda i, t, p: [(c + n, 1)])


# ------------------------------------------------------------ sayap
def panel(i, u, v):
    r = v * (1 - LEKUK[i] * math.sin(math.pi * u))
    return titik_jari(i, r).lerp(titik_jari(i + 1, r), u)


def lengan(u):
    return SW.lerp(SE, u * 2) if u < .5 else SE.lerp(SB, (u - .5) * 2)


def dalam_(u, v):
    if u < .001:
        return titik_jari(3, v)
    b = SF[3].lerp(SH, u)
    b.z += math.sin(math.pi * u) * KEDUT
    p = lengan(u).lerp(b, v)
    if u < .3:
        p = p.lerp(titik_jari(3, v), (1 - u / .3) ** 2)
    return p + V(0, math.sin(v * math.pi) * .1, 0)


def depan(u, v):
    b = (SB + V(-.15, .02, .55)).lerp(SW, u)
    b.z -= math.sin(math.pi * u) * .35
    return lengan(1 - u).lerp(b, v)


UVW = lambda p: uv_(R_SAYAP, abs(p.x) / UVW_[0], (p.z - UVW_[1]) / UVW_[2])


def sayap(R, q):
    for s, n in ((1, "L"), (-1, "R")):
        m = lambda p: cermin(p, s)
        P = lengkung([m(V(.35, .55, 1.6)), m(SB), m(SB.lerp(SE, .5) + V(0, .08, .05)), m(SE), m(SE.lerp(SW, .5) + V(0, .05, -.05)), m(SW)], 16 if q else 8)

        def bobot(i, t, p):
            x = abs(p.x)
            if x < BATAS[1]:
                k = halus(BATAS[0], BATAS[1], x)
                return [("chest", 1 - k), ("sh" + n, k)]
            if x < BATAS[3] + .1:
                k = halus(BATAS[2], BATAS[3], x)
                return [("sh" + n, 1 - k), ("el" + n, k)]
            k = halus(BATAS[4], BATAS[5], x)
            return [("el" + n, 1 - k * .5), ("wr" + n, k * .5)]
        # otot lengan: tebal di bahu, membulat di siku
        R.tabung_(P, lambda i, t: (lambda r: (r, r * .88))((lerp(.47, .19, halus(0, .75, t)) + .055 * math.sin(t * 9) + .05 * g2(t, .6, .07)) * TEBAL), 8 if q else 5, lambda t, h: uv_(R_KAKI, t, h), bobot)
        for f in range(4):
            k_ = 8 if q else 4
            R.tabung_([m(titik_jari(f, i / k_ * .998)) for i in range(k_ + 1)], lambda i, t: ((.15 * (1 - t * .82) + (.03 if t < .06 else 0) + .04 * g2(t, .5, .06)) * TEBAL_J,) * 2, 5 if q else 3,
                      lambda t, h: uv_(R_TANDUK, h, .10 + .9 * t ** 2.2), lambda i, t, p: (lambda k: [(f"f{f}{n}", 1 - k), (f"g{f}{n}", k)])(halus(.4, .6, t)))
        R.tabung_(lengkung([m(SW), m(SW + V(.18, .14, .55)), m(SW + V(.02, -.16, 1.08))], 6 if q else 3), lambda i, t: ((.14 * (1 - t) + .008) * TEBAL_J,) * 2, 5 if q else 3, lambda t, h: uv_(R_TANDUK, h, t), lambda i, t, p: [("wr" + n, 1)])
        nu, nv = (6, 8) if q else (3, 4)
        gembung = lambda u, v: math.sin(math.pi * u) * math.sin(math.pi * min(1, v * .85 + .08))
        for f in range(3):
            def bobot(u, v, p, f=f):
                e = halus(.4, .6, v * (1 - LEKUK[f] * math.sin(math.pi * u)))
                return [(f"f{f}{n}", (1 - u) * (1 - e)), (f"g{f}{n}", (1 - u) * e), (f"f{f + 1}{n}", u * (1 - e)), (f"g{f + 1}{n}", u * e)]
            R.kisi(lambda u, v: m(panel(f, u, v)), nu, nv, s < 0, lambda u, v, p: UVW(p), bobot, SAYAP, kembung=gembung)

        def bobot(u, v, p):
            e = halus(.4, .6, v)
            dekat = (1 - v) ** 1.6
            jauh, badan_ = (1 - dekat) * (1 - halus(.1, 1, u)), (1 - dekat) * halus(.1, 1, u)
            return [("chest" if u > .92 else "el" + n if u < .5 else "sh" + n, dekat), (("g3" if e > .5 else "f3") + n, jauh), ("hip" if v > .55 or u > .8 else "chest", badan_)]
        R.kisi(lambda u, v: m(dalam_(u, v)), nu + (2 if q else 0), nv, s < 0, lambda u, v, p: UVW(p), bobot, SAYAP, kembung=gembung)
        R.kisi(lambda u, v: m(depan(u, v)), nu, 2 if q else 1, s < 0, lambda u, v, p: UVW(p), lambda u, v, p: (lambda t: [("sh" + n, 1 - t), ("el" + n, t)])(halus(.3, .7, u)), SAYAP, kembung=lambda u, v: 0)


def ekor(R):
    """Bilah di ujung ekor: empat daun pipih bertulang tengah."""
    o = EK[9]
    for arah, panjang, lebar, sisi, z0 in ((V(0, .1, -1), 2.7, .64, V(1, 0, 0), 1.1), (V(0, .55, -1), 1.9, .42, V(0, 1, .55), 1.2), (V(.55, .05, -1), 1.5, .28, V(1, 0, .55), 1.5), (V(-.55, .05, -1), 1.5, .28, V(1, 0, -.55), 1.5)):
        d, sisi = arah.normalized(), sisi.normalized()
        panjang, lebar, z0 = panjang * EKS, lebar * EKS, z0 * EKS
        atas = sisi.cross(d).normalized()
        lalu = None
        for i in range(8):
            t = i / 7
            w = math.sin(t ** .7 * math.pi) * lebar + .015
            p = o + V(0, 0, z0) + d * panjang * t + atas * math.sin(t * 2.4) * panjang * .06
            b = bobot_badan(p.z)
            r = [R.titik(p - sisi * w, b), R.titik(p + atas * .05, b), R.titik(p + sisi * w, b), R.titik(p - atas * .05, b)]
            if lalu:
                for a, c in ((0, 1), (1, 2), (2, 3), (3, 0)):
                    uv = [uv_(R_TANDUK, .1 if a in (0, 2) else .5, .25 + .75 * (t - 1 / 7)), uv_(R_TANDUK, .1 if c in (0, 2) else .5, .25 + .75 * (t - 1 / 7)), uv_(R_TANDUK, .1 if c in (0, 2) else .5, .25 + .75 * t), uv_(R_TANDUK, .1 if a in (0, 2) else .5, .25 + .75 * t)]
                    R.muka([lalu[c], lalu[a], r[a], r[c]], PUTIH, KULIT, uv=[uv[1], uv[0], uv[3], uv[2]], licin=True)
            lalu = r


# ------------------------------------------------------------ penunggang
def penunggang(R, q):
    p0 = DUDUK
    polos = lambda t, h: POLOS_UV
    kulit, rompi, kain, emas, merah, gelap = linear("#b87a50"), linear("#22406e"), linear("#7a4a24"), linear("#e0a83c"), linear("#c22a20"), linear("#1a1416")
    b = lambda i, t, p: [("rider", 1)]
    kep = lambda i, t, p: [("rkep", 1)]
    n = 8 if q else 5
    tub = lambda P, r, w, bb=b, sisi=n, atas=(0, 0, 1): R.tabung_(lengkung(P, max(3, len(P) * (2 if q else 1) + 1)), r, sisi, polos, bb, warna=w, atas=atas, bahan=KAIN)
    Q = lambda x, y, z: p0 + V(x, y, z)
    K = lambda x, y, z: p0 + V(x * KP, y, z)
    # badan condong sedikit ke depan
    tub([Q(0, -.05, -.05), Q(0, .22, -.04), Q(0, .55, .02), Q(0, .82, .05), Q(0, .93, .05)], lambda i, t: ((.20 + .05 * math.sin(t * 3)) * (1 - .55 * halus(.78, 1, t)), (.15 + .03 * math.sin(t * 3)) * (1 - .4 * halus(.78, 1, t))), lambda i, t, a: emas if .24 < t < .36 else kain if t < .3 else rompi if abs(math.cos(a)) > .28 or math.sin(a) < 0 else linear("#f0e2c4"))
    for s in (1, -1):
        tub([Q(.12 * s, .0, .0), K(.42 * s, -.02, .25), K(.66 * s, -.42, .10), K(.70 * s, -.80, -.12), K(.70 * s, -.86, .10)], lambda i, t: (.125 - .05 * t,) * 2, lambda i, t, a: kain if t < .6 else gelap, sisi=6 if q else 4)
        tub([Q(.20 * s, .78, .04), Q(.34 * s, .52, .12), Q(.24 * s, .36, .46), Q(.15 * s, .36, .60)], lambda i, t: (.082 - .03 * t,) * 2, lambda i, t, a: rompi if t < .35 else emas if t < .45 else kulit, sisi=6 if q else 4)
        # tali kekang ke leher
        tub([Q(.15 * s, .36, .60), Q(.45 * s, .20, 1.2), Q(.52 * s, .30, 2.0)], lambda i, t: (.018, .018), gelap, lambda i, t, p: [("rider", 1 - t), ("neck1", t)], 3)
    # kepala, rambut, ikat kepala
    R.bola(Q(0, 1.12, .07), (.155, .185, .165), [("rkep", 1)], lambda i, t, a: gelap if (t > .60 or math.sin(a) < -.15 and t > .25) else kulit, KAIN, (10, 8) if q else (6, 5))
    tub([Q(0, 1.12, .06), Q(0, 1.19, .06), Q(0, 1.24, .055)], lambda i, t: (.172 - .012 * t, .182 - .012 * t), lambda i, t, a: emas if .3 < t < .7 else merah, kep)
    if q:
        for s in (1, -1):
            v = [Q(.02 * s, 1.18, -.11), Q(.10 * s, 1.30, -.30), Q(.20 * s, 1.16, -.34)]
            for w in (v, v[::-1]):
                R.muka([R.titik(p, [("rkep", 1)]) for p in w], merah, KAIN, uv=[POLOS_UV] * 3)
            R.bola(Q(.058 * s, 1.115, .222), (.018, .026, .012), [("rkep", 1)], gelap, KAIN, (5, 3))
    # pelana dan sabuknya
    zp = p0.z
    r = profil(zp)
    tub([V(0, 1.12 + DY, zp - .52), V(0, 1.25 + DY, zp - .30), V(0, 1.22 + DY, zp), V(0, 1.30 + DY, zp + .34)], lambda i, t: (.40, .12), lambda i, t, a: linear("#5a3018"), lambda i, t, p: [("chest", .8), ("neck0", .2)], 8 if q else 5, (0, 1, 0))
    P = [V(math.cos(a) * r[0] * 1.10, TALI + math.sin(a) * (r[1] if math.sin(a) > 0 else r[2]) * 1.05, zp - .05) for a in [i / (14 if q else 8) * math.tau for i in range((14 if q else 8) + 1)]]
    R.tabung_(P, lambda i, t: (.10, .035), 4, polos, lambda i, t, p: [("chest", 1)], warna=emas, atas=(0, 0, 1), bahan=KAIN)
    # selendang panjang yang berkibar
    for w in ((.17, 1), (.17, -1)):
        k = 12 if q else 6
        R.kisi(lambda u, v: Q((u - .5) * 2 * (.10 + .12 * v), .90 - .11 * v, -.12 - 2.35 * v), 2, k, w[1] > 0, lambda u, v, p: POLOS_UV,
               lambda u, v, p: (lambda x, j: [(f"sel{j}", 1 - (x - j)), (f"sel{min(5, j + 1)}", x - j)])(min(4.999, v * 5.4), int(min(4.999, v * 5.4))), KAIN, warna=merah if w[1] > 0 else emas)


# ------------------------------------------------------------ lukisan kulit
def derau_np(X, Y, benih):
    """Derau nilai halus."""
    def h(i, j):
        s = np.sin(i * 127.1 + j * 311.7 + benih * 74.7) * 43758.5453
        return s - np.floor(s)
    i, j = np.floor(X), np.floor(Y)
    u, v = X - i, Y - j
    u, v = u * u * (3 - 2 * u), v * v * (3 - 2 * v)
    return (h(i, j) * (1 - u) + h(i + 1, j) * u) * (1 - v) + (h(i, j + 1) * (1 - u) + h(i + 1, j + 1) * u) * v


def fbm(X, Y, benih, n=4):
    s, a = 0, .5
    for k in range(n):
        s = s + a * derau_np(X, Y, benih + k)
        X, Y, a = X * 2.03 + 3.1, Y * 2.03 + 1.7, a / 2
    return s / (1 - .5 ** n)


def hl(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def cm(a, b, t):
    return a + (b - a) * t[..., None]


def sisik(X, Y):
    """Sisik bertumpuk; ujung bebasnya ke arah +Y. Mengembalikan tinggi, nomor acak, dan celah."""
    atas, no = np.zeros_like(X), np.zeros_like(X)
    for r in range(-1, 2):
        j = np.floor(Y) + r
        g = np.where(np.mod(j, 2) == 1, .5, 0)
        for c in range(-1, 2):
            i = np.floor(X - g) + c
            dx, dy = X - g - i - .5, Y - j - .2
            q = np.hypot(dx * 1.02, np.where(dy > 0, dy * .78, dy * 2.2))
            h = np.where(q < .82, (1 - (q / .82) ** 3) * .55 + (dy + .3) * .28 + .1, 0)
            s = np.sin(i * 12.99 + j * 78.23) * 43758.5
            no = np.where(h > atas, s - np.floor(s), no)
            atas = np.maximum(atas, h)
    return atas, no, 1 - hl(.38, .56, atas)


def larik(w):
    return np.array(w, np.float64)


def motif_batik(a, b):
    """Satu motif per tubuh: a sepanjang pita (sel), b melintang 0..1. Hasil 0..1."""
    x = np.mod(a, 1) - .5
    y = b - .5
    cincin = lambda q, r, w: np.exp(-((q - r) / w) ** 2)
    if MOTIF == "liris":      # udan liris: garis hujan miring rapat dan titik
        m = np.mod(a * 2.6 + b * 2.2, 1)
        return np.clip(cincin(m, .25, .09) + np.exp(-(((m - .72) / .09) ** 2 + ((np.mod(b * 7, 1) - .5) / .22) ** 2)), 0, 1)
    if MOTIF == "kawung":     # empat bulatan lonjong
        r = 0
        for dx, dy in ((.24, .24), (-.24, .24), (.24, -.24), (-.24, -.24)):
            c, s = (x - dx), (y - dy)
            u, v = (c * np.sign(dx) + s * np.sign(dy)) * .707, (c * np.sign(dx) - s * np.sign(dy)) * .707
            r = r + cincin(np.hypot(u / .30, v / .16), 1, .16)
        return np.clip(r + 1 - hl(.04, .09, np.hypot(x, y)), 0, 1)
    if MOTIF == "mega":       # mega mendung: lengkung awan berlapis
        q = np.hypot(x * 1.1, (b - .2) * .85 + .09 * np.cos(x * math.tau * 3))
        return np.clip((cincin(q, .18, .035) + cincin(q, .36, .035) + cincin(q, .56, .035)), 0, 1)
    if MOTIF == "ceplok":     # ceplok: belah ketupat bertingkat
        q = np.abs(x) + np.abs(y)
        return np.clip(cincin(q, .46, .04) + cincin(q, .28, .035) + (1 - hl(.08, .13, q)), 0, 1)
    # truntum: bunga bintang kecil berselang
    r = 0
    for ox, oy, k in ((0, 0, 1.0), (.5, .5, .55), (.5, -.5, .55)):
        dx, dy = np.mod(a - ox, 1) - .5, y - oy * .7
        q, t = np.hypot(dx, dy), np.arctan2(dy, dx)
        r = r + k * (1 - hl(.6, 1.0, q / (.09 + .19 * np.abs(np.cos(t * 4)) ** 3)))
    return np.clip(r, 0, 1)


def lukis(nama="bara"):
    """Warna (alfa = bara di celah sisik dan motif sayap) dan tinggi, langsung di ruang uv."""
    C, H = np.zeros((T_, T_, 4)), np.full((T_, T_), .5)
    C[..., 3] = 0

    def kotak(r):
        x, y, w, h = r
        U, Vv = np.meshgrid((np.arange(w) + .5 - 3) / (w - 6), (np.arange(h) + .5 - 3) / (h - 6))
        return slice(y, y + h), slice(x, x + w), np.clip(U, 0, 1), np.clip(Vv, 0, 1)

    def kulit(S, K, atas, bercak):
        """Warna dasar: perut krem, sisi jingga, punggung merah hati dengan belang."""
        c = np.broadcast_to(larik(BADAN), S.shape + (3,)).copy()
        t = np.clip(atas * .9 + bercak * .6, -1, 1)
        c = cm(c, larik(SISI), hl(.10, -.50, t))
        c = cm(c, larik(PUNGGUNG), hl(.20, .85, t))
        return c

    # badan
    sy, sx, U, Vh = kotak(R_BADAN)
    sy0, sx0 = sy, sx
    s = U * PANJANG[-1]
    jari = np.interp(s, PANJANG, JARI_TENGAH)
    z = np.interp(s, PANJANG, [p.z for p in GARIS])
    # ukuran sisik mengikuti besar badan
    uk = .085 + .125 * np.clip(jari, 0, 1.1)
    ds = np.cumsum(1 / uk[0]) * (s[0, -1] - s[0, 0]) / s.shape[1]
    K = Vh * math.pi * jari
    atas = -np.cos(Vh * math.pi)
    h, no, celah_ = sisik(K / uk, np.broadcast_to(-ds, s.shape))
    bercak = fbm(s * 1.3, K * 1.6, 3) - .5
    c = kulit(s, K, atas, bercak)
    belang = hl(.25, .75, np.sin(s * 2.35 + bercak * 5)) * hl(-.15, .55, atas)
    c = cm(c, larik(PUNGGUNG), belang * .62)
    c *= (.62 + .50 * h + .30 * (no - .5) * .8)[..., None]
    c = cm(c, larik(SISI) * 1.25, np.clip(h - .62, 0, 1) * 1.3 * hl(-.6, .3, atas))
    c *= (1 - .55 * celah_)[..., None]
    # perut: lempeng lebar bertumpuk
    per = .40
    f = np.mod(-s / per + .12 * np.cos(Vh * 9), 1)
    hp = .30 + .55 * hl(0, .85, f) * (1 - hl(.93, 1, f)) - .25 * hl(.18, .235, Vh)
    cp = larik(PERUT) * (.50 + .55 * hl(0, .30, f) * (1 - .55 * hl(.92, 1, f)) + .12 * (fbm(s * 5, K * 9, 11) - .5))[..., None]
    cp = cm(cp, larik(SISI), hl(.10, .235, Vh) * .75)
    pr = 1 - hl(.215, .250, Vh)
    c, h = cm(c, cp, pr), h * (1 - pr) + hp * pr
    batik = 0
    if MOTIF != "parang":
        # pita batik di pinggang badan, ikut menyala
        batik = motif_batik(s / .95, np.clip((Vh - .34) / .36, 0, 1)) * hl(.34, .39, Vh) * (1 - hl(.65, .70, Vh))
        c = cm(c, larik(linear("#ffd48a")), batik * .6)
    C[sy, sx, :3], H[sy, sx] = c, h
    # bara menyala di celah sisik dada, leher, dan bahu
    daerah = hl(-1.2, 1.2, z) * (1 - hl(5.4, 6.3, z) * .4) * hl(.16, .30, Vh) * (1 - hl(.62, .88, Vh))
    C[sy, sx, 3] = np.clip(celah_ * daerah * (.45 + .9 * fbm(s * .9, K * 1.1, 21)) + pr * (1 - hl(0, .10, f)) * hl(.4, 1.8, z) * .8, 0, 1)

    if MOTIF != "parang":
        C[sy0, sx0, 3] = np.clip(C[sy0, sx0, 3] * .6 + batik * .8, 0, 1)

    # kepala
    sy, sx, U, Vh = kotak(R_KEPALA)
    s, atas = U * 2.85, -np.cos(Vh * math.pi)
    K = Vh * 1.35
    uk = .075 + .05 * (1 - U)
    h, no, celah_ = sisik(K / uk, -s / uk)
    bercak = fbm(s * 3, K * 4, 5) - .5
    c = kulit(s, K, atas + .12, bercak)
    c *= (.66 + .46 * h + .22 * (no - .5))[..., None]
    c *= (1 - .45 * celah_)[..., None]
    moncong = hl(.62, .95, U) * hl(-.1, .5, atas)
    c = cm(c, larik(PUNGGUNG) * .8, moncong * .55)
    # celak gelap di sekitar mata dan garis tegas ke belakang
    mata = np.hypot((s - 1.15) / .42, (Vh - .63) / .13)
    c = cm(c, larik(linear("#1c0a0a")), (1 - hl(.55, 1.05, mata)) * .92)
    c = cm(c, larik(UJUNG) * 1.1, (hl(.95, 1.10, mata) * (1 - hl(1.15, 1.42, mata))) * .55)
    c = cm(c, larik(PERUT) * .8, 1 - hl(.20, .33, Vh))
    bibir = np.exp(-((Vh - .335) / .012) ** 2) * hl(.30, .40, U)
    c *= (1 - .65 * bibir)[..., None]
    hidung = np.hypot((s - 2.52) / .10, (Vh - .74) / .055)
    c = cm(c, larik(linear("#120606")), 1 - hl(.6, 1.1, hidung))
    C[sy, sx, :3], H[sy, sx] = c, np.clip(h - .35 * bibir - .4 * (1 - hl(.6, 1.1, hidung)), 0, 1)
    C[sy, sx, 3] = np.clip(celah_ * hl(.2, .4, Vh) * (1 - hl(.5, .8, Vh)) * (1 - hl(.25, .5, U)) * .7 + (1 - hl(.4, .9, hidung)) * .8, 0, 1)

    # kaki dan lengan sayap
    sy, sx, U, Vh = kotak(R_KAKI)
    s, K, atas = U * 4.2, Vh * 1.2, -np.cos(Vh * math.pi)
    uk = .12 - .03 * U
    h, no, celah_ = sisik(K / uk, s / uk)
    bercak = fbm(s * 2, K * 3, 8) - .5
    c = kulit(s, K, atas * .7 + .1, bercak)
    c = cm(c, larik(PUNGGUNG), hl(.45, 1, U) * .75)
    c *= ((.62 + .5 * h + .2 * (no - .5)) * (1 - .5 * celah_))[..., None]
    C[sy, sx, :3], H[sy, sx] = c, h

    # tanduk: bergerigi melintang, ujungnya membara
    sy, sx, Vh, U = kotak(R_TANDUK)
    g = np.mod(U ** .85 * 17 + .06 * np.sin(Vh * 20), 1)
    c = cm(np.broadcast_to(larik(TANDUK), U.shape + (3,)).copy() * 1.25, larik(UJUNG), hl(.55, 1.0, U))
    c *= (.62 + .5 * hl(0, .5, g) + .3 * (fbm(Vh * 30, U * 4, 9) - .5))[..., None]
    C[sy, sx, :3], H[sy, sx] = c, .35 + .4 * hl(0, .7, g) * (1 - U * .7)
    C[sy, sx, 3] = hl(.62, 1.0, U) * .55
    sy, sx, U, Vh = kotak(R_POLOS)
    C[sy, sx, :3] = 1

    # selaput sayap
    sy, sx, U, Vh = kotak(R_SAYAP)
    w, h_ = U.shape[1], U.shape[0]
    peta = np.full((h_, w, 3), np.nan)  # nomor panel, u, v

    def tebar(no, f, n=520):
        for i in range(n + 1):
            u = i / n
            for j in range(0, n + 1):
                p = f(u, j / n)
                a, b = int(3 + abs(p.x) / UVW_[0] * (w - 6)), int(3 + (p.z - UVW_[1]) / UVW_[2] * (h_ - 6))
                if 0 <= a < w and 0 <= b < h_:
                    peta[b, a] = no, u, j / n
    for f in range(3):
        tebar(f, lambda u, v: panel(f, u, v))
    tebar(3, dalam_)
    tebar(4, depan, 260)
    for _ in range(26):  # lebarkan keluar tepi
        kosong = np.isnan(peta[..., 0])
        if not kosong.any():
            break
        for ax, d in ((0, 1), (0, -1), (1, 1), (1, -1)):
            g_ = np.roll(peta, d, ax)
            isi = kosong & ~np.isnan(g_[..., 0])
            peta[isi] = g_[isi]
            kosong = np.isnan(peta[..., 0])
    peta = np.nan_to_num(peta, nan=0.5)
    no, u, v = peta[..., 0], peta[..., 1], peta[..., 2]
    x, zz = U * UVW_[0], Vh * UVW_[2] + UVW_[1]
    bercak = fbm(x * .9, zz * .9, 31) - .5
    lebar = np.where(no < 3, 3.6 * v + .4, 4.4)
    t = np.clip(v + bercak * .28, 0, 1)
    a1, a2, a3 = larik(linear("#6a1512")), larik(linear("#d4441c")), larik(linear("#ffab45"))
    c = cm(cm(np.broadcast_to(a1, U.shape + (3,)).copy(), a2, hl(.05, .55, t)), a3, hl(.55, 1.05, t))
    # urat: cabang dari jari, menipis ke tengah selaput
    urat = np.zeros_like(U)
    for k, (fr, m_) in enumerate(((3.0, 1.0), (6.0, .7), (11.0, .45))):
        q = np.abs(np.mod(v * fr + .9 * np.abs(u - .5) * (2.2 + k) + (fbm(x * 1.4, zz * 1.4, 40 + k) - .5) * 1.3, 1) - .5) * 2
        urat = np.maximum(urat, (1 - hl(.0, .12, 1 - q)) * m_ * (.35 + .65 * np.abs(u - .5) * 2))
    c = cm(c, larik(JARI) * .7, urat * .55)
    tepi = np.minimum(u, 1 - u)
    c *= (.72 + .28 * hl(0, .12, tepi))[..., None]
    kerut = np.sin((u * 26 + bercak * 6)) * hl(.1, .6, v) * .5 + .5
    # parang: pita miring sejajar tepi belakang sayap
    pita = hl(.715, .725, v) * (1 - hl(.925, .935, v)) * (no < 4)
    qv = np.clip((v - .72) / .21, 0, 1)
    miring = np.mod(u * lebar * 1.15 + qv * .95 + .16 * np.sin(qv * math.tau), 1)
    bilah = hl(.10, .16, miring) * (1 - hl(.52, .58, miring))
    isi = np.exp(-((miring - .34) / .035) ** 2) * hl(.12, .2, qv) * (1 - hl(.8, .9, qv))
    titik = np.exp(-(((miring - .79) / .06) ** 2 + ((np.mod(qv * 4, 1) - .5) / .28) ** 2))
    garis = np.exp(-((v - .700) / .0065) ** 2) + np.exp(-((v - .950) / .0065) ** 2) + .8 * np.exp(-((v - .682) / .004) ** 2)
    isian = np.clip(bilah - isi + titik * .9, 0, 1) if MOTIF == "parang" else motif_batik(u * lebar * 1.05, qv)
    motif = np.clip(pita * isian + garis * (no < 4), 0, 1)
    c = cm(c, larik(linear("#4a100e")), pita * (1 - motif) * .50)
    c = cm(c, larik(linear("#ffe2a6")), motif * .88)
    C[sy, sx, :3] = c
    C[sy, sx, 3] = motif
    H[sy, sx] = .45 + .30 * urat + .10 * kerut + .06 * motif
    C[..., :3] = np.clip(C[..., :3], 0, 1) ** (1 / 2.2)
    # alfa tidak pernah nol, karena WebP membuang warna di balik alfa nol
    C[..., 3] = .1 + .9 * C[..., 3]
    simpan_webp(nama + "_warna", C, 84)
    simpan_webp(nama + "_tinggi", np.dstack([H, H, H, np.ones_like(H)]), 80)


def bobot_gpu(o, v):
    T, W = np.zeros((len(o.data.vertices), 4)), np.zeros((len(o.data.vertices), 4))
    for p in o.data.vertices:
        g = sorted(((e.weight, e.group) for e in p.groups), reverse=True)[:4]
        for k, (w, n) in enumerate(g):
            T[p.index, k], W[p.index, k] = n, round(w * 255)
        W[p.index, 0] += 255 - W[p.index].sum()
    return T[v], W[v]


def jadikan(R, nama):
    kembung = {v.index: k for v, k in R.kembung.items()} if not R.bm.verts.index_update() else {}
    o = R.jadi(nama, balik=False)
    for n, _, _ in TULANG:
        o.vertex_groups.new(name=n)
    if kembung:
        # kembung sayap disimpan per titik; muka lain nol
        a = o.data.attributes["pijar"]
        o.data.attributes.remove(a)
        a = o.data.attributes.new("pijar", "FLOAT", "POINT")
        for i, k in kembung.items():
            a.data[i].value = k
    return o


def rangka_blender(objek):
    """Armature sungguhan di berkas .blend supaya bisa digerakkan dan disunting."""
    a = bpy.data.armatures.new("rangka")
    o = bpy.data.objects.new("rangka", a)
    bpy.context.scene.collection.objects.link(o)
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.mode_set(mode="EDIT")
    for n, i, p in TULANG:
        b = a.edit_bones.new(n)
        b.head = B(p)
        anak = [q for _, j, q in TULANG if j == NO[n] and (q - p).length > .1]
        b.tail = B(anak[0]) if anak else B(p) + Vector((0, -.3, 0))
        if i >= 0:
            b.parent = a.edit_bones[TULANG[i][0]]
    bpy.ops.object.mode_set(mode="OBJECT")
    for m in objek:
        m.parent = o
        m.modifiers.new("rangka", "ARMATURE").object = o


# ------------------------------------------------------------ alat bantu untuk tubuh lain
def rantai_ekor(n_langkah, susut, lekuk_y=0.0, lekuk_x=0.0):
    """Sepuluh sendi ekor; `lekuk_*` membuatnya meliuk sejak pose diam."""
    z, r = -2.7, []
    for i in range(10):
        r.append(V(lekuk_x * math.sin(i * .72), -.02 - .05 * i + lekuk_y * math.sin(i * .85), z))
        z -= n_langkah - i * susut
    return r


def bentuk_sayap(sb, se, sw, sf, sh, lekuk, tebal=1.0, tebal_j=1.0, kedut=1.5):
    """Ganti rangka sayap; bobot otot dan atlas selaput ikut disesuaikan."""
    global SB, SE, SW, SF, SH, LEKUK, TEBAL, TEBAL_J, KEDUT, BATAS, UVW_
    SB, SE, SW, SH, SF = V(*sb), V(*se), V(*sw), V(*sh), [V(*p) for p in sf]
    LEKUK, TEBAL, TEBAL_J, KEDUT = lekuk, tebal, tebal_j, kedut
    BATAS = [SB.x * .45, SB.x * 1.54, SE.x - min(.55, SE.x * .2), SE.x + min(.55, SE.x * .2), SW.x - min(.6, SW.x * .1), SW.x]
    zz = [p.z for p in SF] + [SH.z]
    z0 = min(zz) - 1.0
    UVW_ = [max(abs(p.x) for p in SF) + .7, z0, max(SB.z, SW.z, *zz) + 2.0 - z0]


def pas_duduk():
    """Letakkan pelana di atas punggung tubuh ini."""
    global DUDUK_P, DY, TALI, KP
    z = 2.32
    r = profil(z)
    y = min(GARIS, key=lambda p: abs(p.z - z)).y
    DUDUK_P = V(0, y + r[1] - .03, z)
    DY, TALI, KP = DUDUK_P.y - 1.30, y, min(1.5, max(.72, r[0]))
    susun()


def lembar(R, titik, bobot, bahan=KULIT, kotak=None, uv=None):
    """Satu muka pipih (terlihat dari dua sisi di game)."""
    kotak = kotak or R_TANDUK
    uv = uv or [(.3, .4)] * len(titik)
    R.muka([R.titik(p, bobot) for p in titik], PUTIH, bahan, uv=[uv_(kotak, *e) for e in uv])


def buat(nama):
    bersih()
    objek, isi = [], []
    for k, q in ((0, True), (1, False)):
        d = 0 if q else 1
        R = Naga()
        R.kembung = {}
        badan(R, RING[d], SISI_B[d])
        n0 = len(R.bm.verts)
        kepala(R, q)
        if KS != 1:
            R.bm.verts.ensure_lookup_table()
            pusat = B(N[5])
            for v in list(R.bm.verts)[n0:]:
                v.co = pusat + (v.co - pusat) * KS
        if DURI_H > 0:
            duri(R, NDURI[d])
        for a, K_, induk in (("f", KAKI_D, "chest"), ("h", KAKI_B, "hip")):
            if K_[5]:
                kaki(R, a + "a", a + "b", a + "c", K_[3], K_[4], q, induk)
        sayap(R, q)
        if EKS > 0:
            ekor(R)
        for f in HIAS:
            f(R, q)
        objek.append(jadikan(R, f"{nama}_{k}"))
        R = Naga()
        R.kembung = {}
        penunggang(R, q)
        objek.append(jadikan(R, f"penunggang_{k}"))
    for o in objek:
        b = pohon_bvh([x for x in objek if x.name[-1] == o.name[-1]])
        isi.append(urai(o, lambda P, Nn: celah(P, Nn, b, 1.5, 24) ** .8, tulang=bobot_gpu))
    tulis(nama + ".sbm", isi, [(n, i, B(p)) for n, i, p in TULANG])
    lukis(nama)
    rangka_blender(objek)
    simpan(nama)


susun()

if __name__ == "__main__":
    buat("bara")
