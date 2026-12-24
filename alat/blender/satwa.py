"""Perkakas makhluk: lembaran sayap dan kain, sisik, bulu, mata, ukiran, lalu jalur ekspor untuk musuh kecil.

Satu makhluk tersusun dari beberapa `Lapis`. Tiap lapis dipahat, diringankan, dan dipanggang dengan jatah segitiga
dan ruang teksturnya sendiri, lalu semuanya menjadi satu jaring, satu tekstur, dan satu rangka.
Hasilnya `<nama>.sbm` berisi `<nama>_0` (dekat, bertekstur) dan bila diminta `<nama>_1` (jauh, warna per titik).
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from manusia import *
from pahat import _acak as ACAK
from mathutils.kdtree import KDTree

TAU = math.tau


# ---------- bentuk tambahan
def garis_lengkung(titik, n=6):
    """Kurva Catmull-Rom tertutup lewat titik-titik 2D."""
    T, k = [np.array(t, float) for t in titik], len(titik)
    hasil = []
    for i in range(k):
        a, b, c, d = T[(i - 1) % k], T[i], T[(i + 1) % k], T[(i + 2) % k]
        for j in range(n):
            t = j / n
            hasil.append(.5 * ((2 * b) + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    return np.array(hasil)


def lekuk(a, b, dalam, n=7, pusat=None):
    """Titik-titik dari a ke b yang melengkung sedalam `dalam` ke arah `pusat` (atau ke kanan arah jalan)."""
    a, b = np.array(a, float), np.array(b, float)
    d = b - a
    o = np.array((d[1], -d[0])) / max(np.linalg.norm(d), 1e-9)
    if pusat is not None and o @ (np.array(pusat, float) - (a + b) / 2) < 0:
        o = -o
    return [tuple(a + d * t + o * dalam * math.sin(math.pi * t) ** .8) for t in (i / n for i in range(n))]


def jarak_bidang(G, u, v):
    """Jarak bertanda ke segi banyak 2D; negatif di dalam."""
    G = np.array(G, F)
    P = np.stack([u, v], 1).astype(F)
    d = np.full(len(P), 1e9, F)
    s = np.ones(len(P), F)
    for i in range(len(G)):
        a, b = G[i], G[i - 1]
        e, w = b - a, P - a
        t = np.clip((w @ e) / max(e @ e, 1e-12), 0, 1)
        q = w - t[:, None] * e
        d = np.minimum(d, (q * q).sum(1))
        c1, c2, c3 = P[:, 1] >= a[1], P[:, 1] < b[1], e[0] * w[:, 1] > e[1] * w[:, 0]
        s = np.where((c1 & c2 & c3) | (~c1 & ~c2 & ~c3), -s, s)
    return s * np.sqrt(d)


class Satwa(Pahat):
    """Pahat dengan kelompok bagian, lembaran tipis, dan bobot tulang sepanjang jalur."""

    def __init__(s, nama):
        super().__init__(nama)
        s.kini, s.ao = "badan", 1.0

    def fungsi(s, *a, **k):
        super().fungsi(*a, **k)
        s.p[-1].grup, s.p[-1].jalur = s.kini, None

    def jalur(s, koor, simpul):
        """Bobot bagian terakhir berpindah lurus menurut `koor(P)`: simpul = [(nilai, tulang), ...]."""
        s.p[-1].jalur = (koor, np.array([a for a, _ in simpul], F), np.array([s.no[b] for _, b in simpul]))

    def lembar(s, garis, tulang, bahan, O=(0, 0, 0), U=(1, 0, 0), V=(0, 1, 0), W=None, tinggi=None, tebal=.01, k=.008, rapat=.86, kurang=False):
        """Lembaran bertepi `garis` di bidang (U, V), melengkung menurut `tinggi(u, v)`. `tebal` separuh tebal, boleh fungsi."""
        G = np.array(garis, F)
        O, U, V = (np.array(x, F) for x in (O, U, V))
        W = np.cross(U, V) if W is None else np.array(W, F)
        z = tinggi or (lambda u, v: np.zeros(len(u), F))
        t = tebal if callable(tebal) else (lambda u, v: np.full(len(u), tebal, F))

        def bidang(P):
            q = P - O
            u, v = q @ U, q @ V
            return u, v, q @ W - z(u, v).astype(F)

        def f(P):
            u, v, w = bidang(P)
            r = t(u, v).astype(F)
            return np.hypot(np.maximum(jarak_bidang(G, u, v) + r, 0), w * F(rapat)) - r

        def lokal(P):
            u, v, w = bidang(P)
            return np.stack([u, v, w, jarak_bidang(G, u, v), np.zeros(len(P), F)], 1).astype(F)
        uu, vv = (x.ravel() for x in np.meshgrid(np.linspace(G[:, 0].min(), G[:, 0].max(), 24), np.linspace(G[:, 1].min(), G[:, 1].max(), 24)))
        zz = z(uu.astype(F), vv.astype(F))
        S = O + uu[:, None] * U + vv[:, None] * V + zz[:, None] * W
        r = float(np.max(t(uu.astype(F), vv.astype(F)))) + .012
        s.fungsi(f, S.min(0) - r, S.max(0) + r, tulang, bahan, k, kurang, lokal)

    def duri(s, a, b, r, tulang, bahan, bengkok=(0, 0, 0), k=.01, n=4, pipih=None, pangkat=.75):
        """Tanduk, taring, atau cakar runcing dari a ke b."""
        a, b, c = np.array(a, float), np.array(b, float), np.array(bengkok, float)
        T = [a + (b - a) * t + c * 4 * t * (1 - t) for t in np.linspace(0, 1, n + 1)]
        s.rantai(T, [r * max(1 - t, 0) ** pangkat + .001 for t in np.linspace(0, 1, n + 1)], tulang, bahan, k, pipih=pipih)

    def bobot(s, P, lembut):
        T, B = super().bobot(P, lembut)
        if not any(p.jalur for p in s.p):
            return T, B
        _, m = s.jarak(P, .05, False, True)
        for i, p in enumerate(s.p):
            g = m == i
            if not p.jalur or not g.any():
                continue
            koor, x, tl = p.jalur
            c = np.clip(koor(P[g]), x[0], x[-1])
            j = np.clip(np.searchsorted(x, c, side="right") - 1, 0, len(x) - 2)
            f = (c - x[j]) / np.maximum(x[j + 1] - x[j], 1e-6)
            f = f * f * (3 - 2 * f)
            q, w = np.zeros((g.sum(), 4), np.uint8), np.zeros((g.sum(), 4), np.uint8)
            b = np.round(f * 255).astype(np.uint8)
            sama = tl[j] == tl[j + 1]
            b[sama] = 0
            q[:, 0], q[:, 1], w[:, 0], w[:, 1] = tl[j], tl[j + 1], 255 - b, b
            T[g], B[g] = q, w
        return T, B


# ---------- corak permukaan: semuanya mengembalikan larik 0..1
def puncak(d, l):
    return np.exp(-(d / l) ** 2)


def sisik(L, n, besar, alur=1.0):
    """Sisik bertumpuk pada `rantai` yang berjalan dari kepala ke ekor: tinggi, tepi, acak per sisik."""
    x, y = L[:, 3] / TAU * n, L[:, 2] / besar * alur
    j = np.floor(y)

    def ubin(j):
        t, g = y - j, .5 * (j % 2)
        i = np.floor(x - g)
        dx = x - g - i - .5
        w = .53 * np.sqrt(np.clip(1 - np.clip((t - .55) / 1.05, 0, 1) ** 2, 0, 1))
        return t, dx, w, i % n * 37 + j * 113
    t1, d1, w1, a1 = ubin(j - 1)
    t0, d0, w0, a0 = ubin(j)
    atas = np.abs(d1) < w1
    t, d, w, a = (np.where(atas, p, q) for p, q in ((t1, t0), (d1, d0), (w1, w0), (a1, a0)))
    tepi = np.clip((w - np.abs(d)) / .16, 0, 1)
    h = (.35 + .42 * t / 1.6) * (.45 + .55 * tepi ** .6) + .16 * puncak(d, .10) * (t < 1.4)
    return h, tepi, ACAK[(a.astype(np.int64) * 2654435 + 91) & 4095]


def kerikil(P, f, goyang=.85):
    """Sisik bulat tak beraturan untuk kepala dan perut kaki: tinggi dan tepi."""
    a, b = sel(P * f, goyang)
    e = b - a
    return tangga(.02, .34, e), e


def retak(P, f=5.0, lebar=.045, acak=3.1):
    """Garis retak bercabang 0..1, putus-putus supaya tidak seperti jala."""
    a, b = sel(P * f + .55 * awan(P * f * 1.7 + acak)[:, None], .95)
    return tangga(lebar, lebar * .25, b - a) * tangga(.44, .56, awan(P * f * .55 + acak, 2))


def bulu(u, v, lebar, panjang, miring=.35):
    """Bulu bersusun: u melintang, v dari pangkal ke ujung. Tinggi, tepi, poros, acak per bulu."""
    y = v / panjang
    j = np.floor(y)

    def helai(j):
        t = y - j
        x = u / lebar - .5 * (j % 2) - miring * (t - .5)
        i = np.floor(x)
        d = x - i - .5
        w = .54 * np.sqrt(np.clip(1 - np.clip((t - .75) / .95, 0, 1) ** 2, 0, 1))
        return t, d, w, i * 37 + j * 113
    t1, d1, w1, a1 = helai(j - 1)
    t0, d0, w0, a0 = helai(j)
    atas = np.abs(d1) < w1
    t, d, w, a = (np.where(atas, p, q) for p, q in ((t1, t0), (d1, d0), (w1, w0), (a1, a0)))
    tepi, poros_ = np.clip((w - np.abs(d)) / .14, 0, 1), puncak(d, .055)
    serat = np.abs(np.sin((t * 9 + np.abs(d) * 7) * math.pi))
    h = (.4 + .35 * t / 1.7) * (.5 + .5 * tepi ** .5) + .18 * poros_ + .05 * serat
    return h, tepi, poros_, ACAK[(a.astype(np.int64) * 2654435 + 17) & 4095]


def kawung(u, v, s=.1):
    """Kawung: empat kelopak lonjong mengelilingi titik; 1 pada kelopak."""
    x, y = u / s, v / s
    x, y = x - np.floor(x) - .5, y - np.floor(y) - .5
    a, b = (x + y) / 1.414, (x - y) / 1.414
    e = lambda p, q: np.hypot((np.abs(p) - .34) / .27, q / .155) - 1
    d = np.minimum(e(a, b), e(b, a))
    isi = tangga(.10, -.10, d) * (1 - .8 * tangga(.05, -.05, np.minimum(np.hypot((np.abs(a) - .34) / .13, b / .035), np.hypot((np.abs(b) - .34) / .13, a / .035)) - 1))
    return np.maximum(isi, tangga(.055, .035, np.hypot(x, y)))


def megamendung(u, v, s=.2):
    """Mega mendung Cirebon: tingkat gradasi awan 0..1 (1 di tepi putih)."""
    x, y = u / s, v / s * 1.7
    j = np.floor(y)
    d = np.full(len(x), 9.0)
    for r in (-1, 0, 1):
        jj = j + r
        g = (jj % 2) * .5
        for c in (-.32, 0, .32):
            i = np.round(x - g - c)
            q = np.hypot((x - g - c - i) / (.27 - .10 * abs(c)), (y - jj - .5 + abs(c) * .75) / (.62 - .5 * abs(c))) - 1
            d = np.minimum(d, q)
    t = np.clip(-d, 0, 1) * 5.2
    return np.where(d < 0, 1 - np.clip(np.floor(t) / 5, 0, 1), 0.0), tangga(.10, .0, np.abs(d))


def tumpal(u, v, lebar, tinggi):
    """Segitiga tumpal bertingkat, pangkalnya di v = 0: 0 luar, .5 isi, 1 garis."""
    x = np.abs(u / lebar - np.round(u / lebar)) * 2
    y = v / tinggi
    d = 1 - x - y
    return np.where((d > 0) & (y > 0), np.maximum(.5, tangga(.10, .05, np.abs(d - .06)) + tangga(.07, .03, np.abs(d - .30)) * .8), 0)


def lung(u, v, s=.12):
    """Ukiran lung: sulur ikal bersambung sepanjang u, v dari -1 sampai 1. Tinggi 0..1."""
    x = u / s
    i = np.round(x)
    arah = np.where(i % 2 == 0, 1.0, -1.0)
    a, b = (x - i) * 1.9, v * .95 * arah
    r, t = np.hypot(a, b) + 1e-6, np.arctan2(b, a)
    ikal = np.abs(((np.log(r) * 1.35 + t / TAU) % 1) - .5) * 2
    h = tangga(.80, .35, ikal) * tangga(1.05, .82, r)
    batang = puncak(v - .55 * np.sin(x * math.pi + .6), .16)
    daun = tangga(.35, .1, np.abs(np.hypot((x - i - .5) * 2.4, v * 1.1 - .45 * arah) - .28))
    return np.clip(np.maximum(np.maximum(h, batang * .9), daun * .7), 0, 1)


# ---------- bahan siap pakai
def kulit_sisik(n, besar, tua, muda, tinggi=.006, perut=None, corak=None, kasar=.42):
    """Badan bersisik pada rantai; `perut(P, N)` 0..1 memilih pelat perut, `corak(P, L, c, h)` melukis di atasnya."""
    def f(P, L):
        return tinggi * (sisik(L, n, besar)[0] - .4)

    def w(P, L, N, ao, h):
        t, tepi, a = sisik(L, n, besar)
        c = lebur(tua, muda, np.clip(.15 + .6 * (t - .3) + .35 * a + .3 * (awan(P * 5) - .5), 0, 1))
        c = c * (.45 + .55 * tepi[:, None] ** .7)
        e, k = np.zeros(len(P), F), np.full(len(P), kasar, F) + .2 * (1 - tepi)
        if perut:
            c = lebur(c, perut[1], perut[0](P, N, L))
        if corak:
            c, e = corak(P, L, N, c, e)
        return c * (.35 + .65 * ao[:, None]), e, k
    return f, w


def bahan_mata(iris, tepi, pijar=.8, celah=True, putih=None, r_iris=.80):
    """Bola mata yang menatap ke +z sumbu lokalnya."""
    I, T, W0 = rgb(iris), rgb(tepi), rgb(putih or "#f4ead2")

    def w(P, L, N, ao, h):
        R = np.linalg.norm(L[:, :3], axis=1) + 1e-6
        x, y = L[:, 0] / R, L[:, 1] / R
        r = np.hypot(x, y)
        serat = derau(np.stack([np.arctan2(y, x) * 9, r * 5, r * 0], 1))
        c = lebur(I * 1.25, I * .75, .7 * serat)
        c = lebur(c, T, tangga(r_iris * .62, r_iris, r))
        c = lebur(c, W0, tangga(r_iris, r_iris + .06, r))
        p = np.hypot(x / .22, y / .62) if celah else r / .34
        hitam = tangga(1.12, .88, p)
        c = lebur(c, rgb("#080406"), hitam)
        c = lebur(c, np.ones(3, F), tangga(.17, .10, np.hypot(x + .24, y - .30)))
        return c, pijar * (1 - hitam) * tangga(r_iris + .05, r_iris - .1, r), np.full(len(P), .10)
    return None, w


def bahan_tulang(c1, c2, alur=30, kasar=.38, f=.0016):
    """Tanduk dan taring: gelap di pangkal, berguris melingkar."""
    A, B_ = rgb(c1), rgb(c2)

    def w(P, L, N, ao, h):
        t = L[:, 2] / max(float(L[:, 2].max()), 1e-6)
        c = lebur(A, B_, tangga(.0, .75, t)) * (.8 + .25 * awan(P * np.array((40, 40, 40), F))[:, None])
        return c * (.45 + .55 * ao[:, None]), np.zeros(len(P)), np.full(len(P), kasar)
    return (lambda P, L: f * np.sin(L[:, 2] * alur * TAU)), w


def bahan_emas(tua="#5b3409", muda="#dca03a", kasar=.30, ukir=0.0, f=60):
    A, B_ = rgb(tua), rgb(muda)

    def w(P, L, N, ao, h):
        g = gurat(P * f, 2) if ukir else awan(P * f * .4)
        c = lebur(A, B_, np.clip(.12 + .70 * tangga(.3, .95, ao) + .75 * (g - .45), 0, 1))
        return c, np.zeros(len(P)), np.full(len(P), kasar, F) + .15 * (1 - ao)
    return ((lambda P, L: ukir * (gurat(P * f, 2) - .5)) if ukir else None), w


def bahan_polos(c1, c2, kasar=.6, f=20, tinggi=0.0, pijar=0.0, serat=None):
    A, B_ = rgb(c1), rgb(c2)
    q = np.array(serat or (1, 1, 1), F)

    def w(P, L, N, ao, h):
        c = lebur(A, B_, awan(P * f * q)) * (.4 + .6 * ao[:, None])
        return c, np.full(len(P), pijar), np.full(len(P), kasar)
    return ((lambda P, L: tinggi * (gurat(P * f * 1.6 * q, 2) - .5)) if tinggi else None), w


# ---------- dari pahatan ke permainan
# ---------- bagian siap pakai
def sayap(n, h, s, S0, E0, W0, jari, belakang, bahan="selaput", rangka="tulangsayap", induk="badan", tebal=.012, gembung=.06, dalam=.12, jr=(.07, .05, .036), rj=.022, koyak=0.0, depan=.05, cakar=None):
    """Sayap selaput satu sisi (s = 1 kiri makhluk, -1 kanan), titik ditulis untuk +x. Tulangnya sayap, lengan, ujung + h.
    Selaput menggembung di antara jari-jarinya; `koyak` menambah takikan di tepi belakang."""
    S0, E0, W0, belakang = (np.array(q, float) for q in (S0, E0, W0, belakang))
    J = [np.array(q, float) for q in jari]
    m = lambda q: (q[0] * s, q[1], q[2])
    n.sendi("sayap" + h, induk, m(S0))
    n.sendi("lengan" + h, "sayap" + h, m(E0))
    n.sendi("ujung" + h, "lengan" + h, m(W0))
    X = [(S0[0] * .4, S0[2]), (E0[0], E0[2]), (W0[0], W0[2])]
    for q in sorted(J, key=lambda q: q[0]):
        if q[0] > X[-1][0] + .03:
            X.append((q[0], q[2]))
    xs, zs = zip(*X)
    pus = W0[:2]
    sudut = [math.atan2(q[1] - pus[1], q[0] - pus[0]) for q in J] + [math.atan2(belakang[1] - pus[1], belakang[0] - pus[0])]
    sudut = [a + (TAU if a < sudut[0] - .01 else 0) for a in sudut]

    def tinggi(u, v):
        x, dx, dy = np.abs(u), np.abs(u) - pus[0], v - pus[1]
        r, a = np.hypot(dx, dy), np.arctan2(dy, dx)
        a = np.where(a < sudut[0] - .3, a + TAU, a)
        i = np.clip(np.searchsorted(sudut, a) - 1, 0, len(sudut) - 2)
        q = np.array(sudut)
        t = np.clip((a - q[i]) / np.maximum(q[i + 1] - q[i], 1e-4), 0, 1)
        return np.interp(x, xs, zs) + gembung * np.sin(math.pi * t) * tangga(.02, .5, r) * (a > q[0])
    lp = depan
    G = [(S0[0] * .5, S0[1] - lp), (E0[0], E0[1] - lp * .5), tuple(W0[:2] + np.array((0, -lp * .4)))]
    G += lekuk(G[-1], J[0][:2], -.02, 4)[1:]
    ujung = J + [belakang]
    for i in range(len(ujung) - 1):
        p0, p1 = ujung[i][:2], ujung[i + 1][:2]
        d = dalam * np.linalg.norm(p1 - p0)
        if koyak:
            t = (p0 + p1) / 2
            t = t + (pus - t) * koyak
            G += lekuk(p0, t, d * .8, 4, pus) + lekuk(t, p1, d * .8, 4, pus)
        else:
            G += lekuk(p0, p1, d, 7, pus)
    G += [tuple(belakang[:2]), (S0[0] * .4, (S0[1] + belakang[1]) / 2)]
    n.lembar(G, "sayap" + h, bahan, U=(s, 0, 0), V=(0, 1, 0), W=(0, 0, 1), tinggi=tinggi, tebal=tebal, k=.012)
    kx = lambda P: P[:, 0] * s
    lerp = lambda a, b, t: a[0] + (b[0] - a[0]) * t
    simpul = [(S0[0] * .8, induk), (lerp(S0, E0, .35), "sayap" + h), (lerp(S0, E0, .75), "sayap" + h), (lerp(E0, W0, .25), "lengan" + h), (lerp(E0, W0, .8), "lengan" + h), (W0[0] + .10, "ujung" + h)]
    n.jalur(kx, simpul)
    n.rantai([m(S0), m((S0 + E0) / 2 + np.array((0, 0, .01))), m(E0)], jr if len(jr) == 3 else jr[:3], "sayap" + h, rangka, .025)
    n.jalur(kx, simpul)
    n.rantai([m(E0), m(W0)], [jr[2], jr[2] * .85], "lengan" + h, rangka, .015)
    n.jalur(kx, simpul)
    for q in J:
        T = [W0 + (q - W0) * t for t in (0, .33, .67, 1.02)]
        T = [m((t[0], t[1], float(np.interp(t[0], xs, zs)) + tebal * .3)) for t in T]
        n.rantai(T, [rj, rj * .8, rj * .6, .003], "ujung" + h, rangka, .008)
        n.jalur(kx, simpul)
    if cakar:
        n.duri(m(W0), m(W0 + np.array(cakar)), rj * .95, "ujung" + h, "tanduk", (0, 0, .01), .006, 3)
        n.jalur(kx, simpul)
    return np.array(G)


def kepak_sayap(a, kuat=1.0, dasar=.08):
    """Sudut tulang sayap pada fase `a`: pangkal memimpin, ujungnya menyusul."""
    r = {}
    for h, s in (("L", 1), ("R", -1)):
        r["sayap" + h] = (0, -s * (dasar + .55 * math.sin(a)) * kuat, s * .06 * math.cos(a) * kuat)
        r["lengan" + h] = (0, -s * .34 * math.sin(a - .7) * kuat, s * .06 * math.cos(a - .5) * kuat)
        r["ujung" + h] = (0, -s * .40 * math.sin(a - 1.35) * kuat, 0)
    return r


def warna_selaput(tua, muda, garis="#c98a2c", dasar="#160a1e", pita=.12, s=.09, corak="parang", pusat=(0, 0), pijar=None, tengah=.25):
    """Selaput sayap: pembuluh, gradasi, dan pita batik emas menyusuri tepinya. `pijar`: warna ujung yang menyala."""
    A, B_, E, D = rgb(tua), rgb(muda), rgb(garis), rgb(dasar)

    def w(P, L, N, ao, h):
        u, v, d = np.abs(L[:, 0]), L[:, 1], -L[:, 3]
        c = lebur(A, B_, np.clip(.15 + .8 * awan(P * 3.5) + .2 * (N[:, 2] < 0), 0, 1))
        urat = tangga(.70, .86, gurat(np.stack([u * 6, v * 6, u * 0], 1), 2))
        c = lebur(c, A * .5, urat * .7)
        pada = tangga(pita, pita * .95, d) * tangga(pita * .10, pita * .15, d)
        m = parang(u, v, s * .7) if corak == "parang" else kawung(u, v, s)
        c = lebur(c, lebur(D, E, m), pada * .95)
        c = lebur(c, E, np.clip(puncak(d - pita, pita * .05) + puncak(d - pita * .10, pita * .07), 0, 1))
        if tengah:
            c = lebur(c, B_ * 1.6, tengah * kawung(u, v, s * 1.6) * tangga(pita * 1.2, pita * 1.7, d))
        e = np.zeros(len(P))
        if pijar:
            e = .75 * pada * m
            c = lebur(c, rgb(pijar), .8 * pada * m)
        return c * (.45 + .55 * ao[:, None]), e, np.full(len(P), .6)
    return (lambda P, L: .0035 * (gurat(np.stack([L[:, 0] * 6, L[:, 1] * 6, L[:, 0] * 0], 1), 2) - .5)), w


def bahan_cat(c1, c2, f=6, kasar=.38, aus=.5, tinggi=.0025):
    """Kayu ukir bercat: serat halus dan cat yang aus di celahnya."""
    A, B_ = rgb(c1), rgb(c2)

    def w(P, L, N, ao, h):
        c = lebur(A, B_, np.clip(.2 + .9 * awan(P * f), 0, 1))
        c = lebur(c, A * .45, aus * tangga(.62, .82, gurat(P * f * np.array((3, 3, 1), F), 2)))
        return c * (.35 + .65 * ao[:, None]), np.zeros(len(P)), np.full(len(P), kasar)
    return (lambda P, L: tinggi * (gurat(P * f * np.array((3, 3, 1), F), 2) - .5)), w


def bahan_pijar(c, e=.95):
    C = rgb(c)
    return None, lambda P, L, N, ao, h: (np.tile(C, (len(P), 1)), np.full(len(P), e, F), np.full(len(P), .3, F))


def mata_melotot(n, s, c, r, arah, tl, mata="mata", kelopak=None, tebal=.022, k=.004):
    """Bola mata menonjol dengan bingkai cincin."""
    R = poros((arah[0] * s, arah[1], arah[2]))
    c = np.array((c[0] * s, c[1], c[2]), float)
    n.elips(c, r, tl, mata, .001, R=R)
    if kelopak:
        n.cincin(c + R[:, 2] * r * .32, r * .97, tebal, tl, kelopak, k, R)


class Lapis:
    """Sebagian pahatan `p` (kelompok `grup`, atau semuanya) dengan jatah segitiga dan ruang teksturnya sendiri.
    `skala` dan `geser` memindahkannya ke badan induk; `induk` nama tulang tempat tulang pertamanya menempel."""

    def __init__(s, p, segitiga, langkah, grup=None, uv=1.0, eps=.003, dasar=.010, lembut=.05, jauh=0, ao=1.0, skala=1.0, geser=(0, 0, 0), induk=None):
        s.p, s.segitiga, s.langkah, s.grup = p, segitiga, langkah, {grup} if isinstance(grup, str) else grup
        s.uv, s.eps, s.dasar, s.lembut, s.jauh, s.ao = uv, eps, dasar, lembut, jauh, ao
        s.skala, s.geser, s.induk = skala, np.array(geser, float), induk

    def jaring(s, langkah=None):
        """Mesh rinci kelompok ini, tanpa muka yang terkubur di kelompok lain."""
        p, semua = s.p, s.p.p
        if s.grup:
            p.p = [x for x in semua if x.grup in s.grup]
        ob = p.jaring(langkah or s.langkah)
        lain = [x for x in semua if s.grup and x.grup not in s.grup and not x.kurang]
        if lain:
            p.p = [x for x in semua if x.grup not in s.grup]
            me = ob.data
            c = np.empty(len(me.polygons) * 3, F)
            me.polygons.foreach_get("center", c)
            d = p._potong(lambda P: p.jarak(P, .03, False), c.reshape(-1, 3))
            buang = np.flatnonzero(d < -max(s.langkah * 2.5, .012))
            if len(buang):
                bm = bmesh.new()
                bm.from_mesh(me)
                bm.faces.ensure_lookup_table()
                bmesh.ops.delete(bm, geom=[bm.faces[i] for i in buang], context="FACES")
                bm.to_mesh(me)
                bm.free()
        p.p = semua
        return ob


def _titik(me):
    P = np.empty(len(me.vertices) * 3, F)
    me.vertices.foreach_get("co", P)
    return P.reshape(-1, 3)


def _pasang_titik(me, P):
    me.vertices.foreach_set("co", np.asarray(P, F).ravel())
    me.update()


def _ringankan(ob, segitiga):
    ob.data.calc_loop_triangles()
    n = len(ob.data.loop_triangles)
    if segitiga < n:
        m = ob.modifiers.new("ringan", "DECIMATE")
        m.ratio, m.use_collapse_triangulate = segitiga / n, True
        terapkan(ob)
    for f in ob.data.polygons:
        f.use_smooth = True
    return ob


def _salin(ob, nama):
    o = ob.copy()
    o.data, o.name = ob.data.copy(), nama
    bpy.context.scene.collection.objects.link(o)
    return o


def _segitiga(me):
    me.calc_loop_triangles()
    tl = np.empty(len(me.loop_triangles) * 3, int)
    me.loop_triangles.foreach_get("loops", tl)
    lv = np.empty(len(me.loops), int)
    me.loops.foreach_get("vertex_index", lv)
    U = np.empty(len(me.loops) * 2, F)
    if me.uv_layers.active:
        me.uv_layers.active.data.foreach_get("uv", U)
    return tl.reshape(-1, 3), lv, U.reshape(-1, 2)


def _bakar(l, P, tl, lv, U, siapa, bob, peta, pilih):
    """Panggang piksel milik segitiga `pilih` dari pahatan lapis `l`. P dalam satuan pahatan lapis itu."""
    p = l.p
    isi = pilih[np.maximum(siapa, 0)] & (siapa >= 0)
    if not isi.any():
        return
    f, b = siapa[isi], bob[isi]
    v = lv[tl[f]]
    pakai = np.unique(v)
    N = np.zeros((len(P), 3), F)
    N[pakai] = p._potong(lambda x: p.arah(x, l.dasar, False), P[pakai])
    A = lambda X: (X[v] * b[:, :, None]).sum(1)
    q, n0 = A(P), satuan(A(N))
    batas = l.dasar * 3.3
    for _ in range(3):
        q = q - n0 * np.clip(p._potong(lambda x: p.jarak(x, .05), q), -batas, batas)[:, None]
    nt = p._potong(lambda x: p.arah(x, l.eps), q)
    # bagian yang terlalu tipis memberi arah kacau: kembalikan ke arah muka
    nt = np.where(((nt * n0).sum(1) < .05)[:, None], n0, nt)
    hasil = [p.permukaan(q[i:i + 300000], nt[i:i + 300000], l.ao) for i in range(0, len(q), 300000)]
    W, E, K, O = (np.concatenate(x) for x in zip(*hasil))
    V, u = P[v], U[tl[f]]
    e1, e2, d1, d2 = V[:, 1] - V[:, 0], V[:, 2] - V[:, 0], u[:, 1] - u[:, 0], u[:, 2] - u[:, 0]
    fn = np.cross(e1, e2)
    D = np.maximum((fn * fn).sum(1), 1e-18)[:, None]
    g1, g2 = np.cross(e2, fn) / D, np.cross(fn, e1) / D
    gu, gv = g1 * d1[:, :1] + g2 * d2[:, :1], g1 * d1[:, 1:] + g2 * d2[:, 1:]
    rata = lambda g: g - n0 * (g * n0).sum(1, keepdims=True)
    gu, gv = rata(gu), rata(gv)
    s = 1 / np.maximum(np.sqrt(np.maximum((gu * gu).sum(1), (gv * gv).sum(1))), 1e-9)[:, None]
    Tg, Bg = gu * s, gv * s
    c = np.maximum((nt * n0).sum(1, keepdims=True), .3)
    m = nt / c - n0
    a, bb, cc, x, y = (Tg * Tg).sum(1), (Tg * Bg).sum(1), (Bg * Bg).sum(1), (m * Tg).sum(1), (m * Bg).sum(1)
    det = np.where(np.abs(a * cc - bb * bb) < 1e-6, 1e9, a * cc - bb * bb)
    nx, ny = np.clip((x * cc - y * bb) / det, -2, 2), np.clip((y * a - x * bb) / det, -2, 2)
    peta[isi] = np.concatenate([np.clip(W, 0, 1) ** (1 / 2.2), (.1 + .9 * E)[:, None], (nx * .25 + .5)[:, None], (ny * .25 + .5)[:, None], O[:, None], K[:, None]], 1)


def _warna_titik(P, V, uv, peta):
    """Warna titik jaring jauh dari tekstur jaring dekat: contoh merata menurut luas, supaya gigi dan tanduk kecil tidak mendominasi.
    V dan uv: tiga sudut tiap segitiga dekat."""
    rng = np.random.default_rng(3)
    luas = np.linalg.norm(np.cross(V[:, 1] - V[:, 0], V[:, 2] - V[:, 0]), axis=1)
    f = rng.choice(len(V), 14000, p=luas / luas.sum())
    a, b = rng.random(len(f)), rng.random(len(f))
    a, b = np.where(a + b > 1, 1 - a, a), np.where(a + b > 1, 1 - b, b)
    k = np.stack([1 - a - b, a, b], 1)[:, :, None]
    n = len(peta)
    x = np.clip(((uv[f] * k).sum(1) * n).astype(int), 0, n - 1)
    C = peta[x[:, 1], x[:, 0]]
    pohon = KDTree(len(f))
    for i, q in enumerate((V[f] * k).sum(1)):
        pohon.insert(q, i)
    pohon.balance()
    # garis yang menyala tipis tetapi terang: dikecilkan bobotnya supaya warna dasarnya yang terlihat dari jauh
    w = 1 - .9 * np.clip((C[:, 3] - .1) / .4, 0, 1)
    G = [[i for _, i, _ in pohon.find_n(q, 28)] for q in P]
    C = np.array([(C[g] * w[g, None]).sum(0) / w[g].sum() for g in G])
    return C[:, :3] ** 2.2, np.clip((C[:, 3] - .1) / .9, 0, 1), C[:, 6]


def pasang_satwa(nama, lapis, klips=(), tekstur=1024, arah=None, mutu=84, simpan_blend=True):
    """Semua lapis menjadi satu berkas model. `klips(tulang)` menerima objek ber-`tulang` dan ber-`no` gabungan."""
    bersih()
    arah = arah or tekstur // 2
    # rangka gabungan
    T = type("Rangka", (), {})()
    T.nama, T.tulang, T.no, peta_t = nama, [], {}, {}
    for l in lapis:
        if id(l.p) in peta_t:
            continue
        ke = []
        for n, i, q in l.p.tulang:
            T.no[n] = len(T.tulang)
            ke.append(len(T.tulang))
            T.tulang.append((n, ke[i] if i >= 0 else (T.no[l.induk] if l.induk else -1), tuple(np.array(q) * l.skala + l.geser)))
        peta_t[id(l.p)] = np.array(ke)
    assert len(T.tulang) <= 72, f"{len(T.tulang)} tulang"
    dekat, jauh = [], []
    for i, l in enumerate(lapis):
        ob = l.jaring()
        ob.name = f"l{i}"
        rinci = len(ob.data.polygons)
        _ringankan(ob, l.segitiga)
        if l.jauh:
            jauh.append((l, _ringankan(_salin(ob, f"j{i}"), l.jauh)))
        dekat.append((l, ob))
        print(f"  lapis {i} {rinci} muka -> {len(ob.data.polygons)}")
    # satukan yang dekat; batas titik tiap lapis diingat
    asal, batas_t, batas_m = [], [0], [0]
    for l, ob in dekat:
        P = _titik(ob.data)
        asal.append(P)
        batas_t.append(batas_t[-1] + len(P))
        batas_m.append(batas_m[-1] + len(ob.data.polygons))
        _pasang_titik(ob.data, P * l.skala * l.uv + np.array((len(asal) * 5, 0, 0)))
    ob = dekat[0][1]
    if len(dekat) > 1:
        ob = gabung(nama + "_0", [o for _, o in dekat])
    ob.name = nama + "_0"
    me = ob.data
    if not me.uv_layers:
        me.uv_layers.new(name="uv")
    bpy.context.view_layer.objects.active = ob
    ob.select_set(True)
    bagi_uv(ob, tekstur)
    tl, lv, U = _segitiga(me)
    siapa, bob, _ = raster(U, tl, tekstur)
    peta = np.zeros((tekstur, tekstur, 8), F)
    milik = np.searchsorted(np.array(batas_t[1:]), lv[tl[:, 0]], side="right")
    for i, (l, _) in enumerate(dekat):
        P = np.zeros((batas_t[-1], 3), F)
        P[batas_t[i]:batas_t[i + 1]] = asal[i]
        _bakar(l, P, tl, lv, U, siapa, bob, peta, milik == i)
    isi = siapa >= 0
    peta = lebarkan(peta, isi, 12)
    kosong = peta[..., 3] < .05
    peta[kosong] = (.4, .4, .4, .1, .5, .5, 1, .8)
    simpan_webp(nama + "_warna", peta[..., :4], mutu)
    kecil = peta
    while len(kecil) > arah:
        kecil = (kecil[::2, ::2] + kecil[1::2, ::2] + kecil[::2, 1::2] + kecil[1::2, 1::2]) / 4
    g = np.concatenate([np.concatenate([kecil[..., 4], kecil[..., 5]], 1), np.concatenate([kecil[..., 6], kecil[..., 7]], 1)], 0)
    simpan_webp(nama + "_arah", np.stack([g, g, g, np.ones_like(g)], -1), 72)
    # titik akhir, arah halus, dan bobot tulang
    akhir, N, Tt, Bt = [], [], [], []
    for i, (l, _) in enumerate(dekat):
        akhir.append(asal[i] * l.skala + l.geser)
        N.append(l.p._potong(lambda x: l.p.arah(x, l.dasar, False), asal[i]))
        t, b = l.p.bobot(asal[i], l.lembut)
        Tt.append(peta_t[id(l.p)][t].astype(np.uint8))
        Bt.append(b)
    akhir, N, Tt, Bt = (np.concatenate(x) for x in (akhir, N, Tt, Bt))
    _pasang_titik(me, akhir)
    nomor = np.empty(len(me.loops), int)
    me.loops.foreach_get("vertex_index", nomor)
    cari = {}

    def bagi(o, v):
        cari["v"] = v
        return Tt[v], Bt[v]
    d0 = urai(ob, tulang=bagi)
    d0["N"], d0["nama"] = N[cari["v"]], nama + "_0"
    extra = [f(l.p) for l in lapis for f in (l.p.tambahan if l is next(x for x in lapis if x.p is l.p) else [])]
    if extra:
        for x, l in zip(extra, [l for l in lapis for _ in (l.p.tambahan if l is next(y for y in lapis if y.p is l.p) else [])]):
            x["P"], x["T"] = x["P"] * l.skala + l.geser, peta_t[id(l.p)][x["T"]]
        d0 = _sambung([d0] + extra, nama + "_0")
    semua = [d0]
    if jauh:
        D = []
        for l, o in jauh:
            P = _titik(o.data)
            # arah dari jaringnya sendiri: titik yang sudah disederhanakan bisa terlepas dari permukaan pahatan
            Nj = np.empty(len(P) * 3, F)
            o.data.vertices.foreach_get("normal", Nj)
            Nj = Nj.reshape(-1, 3)
            i = [x is l for x, _ in dekat].index(True)
            sudut = tl[milik == i]
            W, E, O = _warna_titik(P, asal[i][lv[sudut] - batas_t[i]], U[sudut], peta)
            t, b = l.p.bobot(P, l.lembut)
            tl1, lv1, _ = _segitiga(o.data)
            D.append(dict(P=P * l.skala + l.geser, N=Nj, W=np.clip(W, 0, 1), U=np.zeros((len(P), 2)), bahan=np.full(len(P), 3.0), pijar=E, I=lv1[tl1].ravel(), C=O, T=peta_t[id(l.p)][t].astype(np.uint8), B=b))
        semua.append(_sambung(D + ([_jauh_extra(x) for x in extra] if extra else []), nama + "_1"))
        for _, o in jauh:
            bpy.data.objects.remove(o)
    tulis(nama + ".sbm", semua, T.tulang)
    K = klips(T) if callable(klips) else list(klips)
    tulis_gerak(nama + ".sbm", K)
    if simpan_blend:
        _blend(nama, ob, me, semua, T, K, Tt, Bt)
    return semua


def _jauh_extra(x):
    y = dict(x)
    y["bahan"] = np.full(len(x["P"]), 3.0)
    return y


def _sambung(daftar, nama):
    n0, gab = 0, {"nama": nama}
    for x in daftar:
        x["I"] = np.asarray(x["I"]) + n0
        n0 += len(x["P"])
    for k in ("P", "N", "W", "U", "bahan", "pijar", "I", "C", "T", "B"):
        gab[k] = np.concatenate([x[k] for x in daftar])
    return gab


def _blend(nama, ob, me, semua, T, K, Tt, Bt):
    """Simpan jaring dekat bertekstur, jaring jauh berwarna, rangka, dan geraknya ke .blend."""
    im = bpy.data.images.load(os.path.join(JADI, nama + "_warna.webp"))
    im.pack()
    mt = bpy.data.materials.new(nama)
    mt.use_nodes = True
    n = mt.node_tree
    tx, kr, pt = (n.nodes.new(x) for x in ("ShaderNodeTexImage", "ShaderNodeTexCoord", "ShaderNodeMapping"))
    tx.image = im
    pt.inputs["Scale"].default_value[1] = -1  # berkas game membaca v dari atas
    n.links.new(kr.outputs["UV"], pt.inputs["Vector"])
    n.links.new(pt.outputs["Vector"], tx.inputs["Vector"])
    n.links.new(tx.outputs["Color"], n.nodes["Principled BSDF"].inputs["Base Color"])
    me.materials.clear()
    me.materials.append(mt)
    if len(semua[0]["P"]) and semua[0]["bahan"].max() > 0:  # bilah es dan tempelan lain
        g = semua[0]["bahan"] > 0
        _tempel(nama + "_tempelan", semua[0], g)
    if len(semua) > 1:
        _tempel(nama + "_1", semua[1], np.ones(len(semua[1]["P"]), bool))
    if K:
        rangka(T, ob, K, Tt, Bt)
    for i in bpy.data.images:
        i.filepath = "//" + os.path.basename(i.filepath)
    simpan(nama)


def _tempel(nama, d, pilih):
    ke = np.cumsum(pilih) - 1
    I = d["I"].reshape(-1, 3)
    I = ke[I[pilih[I].all(1)]]
    m = bpy.data.meshes.new(nama)
    m.from_pydata(d["P"][pilih].tolist(), [], I.tolist())
    a = m.color_attributes.new("warna", "FLOAT_COLOR", "POINT")
    w = d["W"][pilih] * (.25 + .75 * d["C"][pilih][:, None])
    a.data.foreach_set("color", np.concatenate([w, np.ones((len(w), 1))], 1).astype(F).ravel())
    p = m.attributes.new("pijar", "FLOAT", "POINT")
    p.data.foreach_set("value", d["pijar"][pilih].astype(F))
    for f in m.polygons:
        f.use_smooth = True
    o = bpy.data.objects.new(nama, m)
    o.hide_render = nama.endswith("_1")
    bpy.context.scene.collection.objects.link(o)


# ---------- potret cepat
def potret(lapis, berkas, pandangan, ukuran=(640, 480), contoh=14, kasar=1.6, lensa=60):
    """Potret pahatan sebelum dipanggang; `kasar` mengalikan langkahnya supaya cepat."""
    bersih()
    mt = bpy.data.materials.new("w")
    mt.use_nodes = True
    t, b = mt.node_tree, mt.node_tree.nodes["Principled BSDF"]
    q, h, e = (t.nodes.new(x) for x in ("ShaderNodeVertexColor", "ShaderNodeAttribute", "ShaderNodeMath"))
    q.layer_name, h.attribute_name, e.operation = "w", "k", "MULTIPLY"
    e.inputs[1].default_value = 4
    for a, c in ((q.outputs["Color"], b.inputs["Base Color"]), (q.outputs["Color"], b.inputs["Emission Color"]), (q.outputs["Alpha"], e.inputs[0]), (e.outputs[0], b.inputs["Emission Strength"]), (h.outputs["Fac"], b.inputs["Roughness"])):
        t.links.new(a, c)
    n = 0
    for l in lapis:
        p = l.p
        ob = l.jaring(l.langkah * kasar)
        me = ob.data
        P = _titik(me)
        N = p._potong(lambda x: p.arah(x, max(l.eps, l.langkah * .7)), P)
        W, E, K, O = (np.concatenate(x) for x in zip(*[p.permukaan(P[i:i + 300000], N[i:i + 300000], l.ao) for i in range(0, len(P), 300000)]))
        a = me.color_attributes.new("w", "FLOAT_COLOR", "POINT")
        a.data.foreach_set("color", np.concatenate([W * (.35 + .65 * O[:, None]), E[:, None]], 1).astype(F).ravel())
        r = me.attributes.new("k", "FLOAT", "POINT")
        r.data.foreach_set("value", K.astype(F))
        for f in me.polygons:
            f.use_smooth = True
        me.materials.append(mt)
        _pasang_titik(me, P * l.skala + l.geser)
        n += len(me.polygons)
        if l is next(x for x in lapis if x.p is p):
            for f in p.tambahan:
                x = f(p)
                mm = bpy.data.meshes.new("t")
                mm.from_pydata((x["P"] * l.skala + l.geser).tolist(), [], x["I"].reshape(-1, 3).tolist())
                c = mm.color_attributes.new("w", "FLOAT_COLOR", "POINT")
                c.data.foreach_set("color", np.concatenate([x["W"], .15 * x["pijar"][:, None]], 1).astype(F).ravel())
                mm.materials.append(mt)
                bpy.context.scene.collection.objects.link(bpy.data.objects.new("t", mm))
    S = bpy.context.scene
    S.render.engine = "CYCLES"
    S.cycles.samples, S.cycles.use_denoising = contoh, True
    S.render.resolution_x, S.render.resolution_y = ukuran
    S.view_settings.view_transform = "AgX"
    d = bpy.data.worlds.new("d")
    d.use_nodes = True
    d.node_tree.nodes["Background"].inputs[0].default_value = (.42, .5, .66, 1)
    d.node_tree.nodes["Background"].inputs[1].default_value = .8
    S.world = d
    s = bpy.data.lights.new("s", "SUN")
    s.energy, s.angle, s.color = 4.2, .05, (1, .9, .76)
    so = bpy.data.objects.new("s", s)
    so.rotation_euler = (.85, .1, .75)
    S.collection.objects.link(so)
    k = bpy.data.cameras.new("k")
    k.lens = lensa
    ko = bpy.data.objects.new("k", k)
    S.collection.objects.link(ko)
    S.camera = ko
    os.makedirs(os.path.dirname(berkas), exist_ok=True)
    for i, (dari, ke) in enumerate(pandangan):
        ko.location = dari
        ko.rotation_euler = (Vector(ke) - Vector(dari)).to_track_quat("-Z", "Y").to_euler()
        S.render.filepath = f"{berkas}_{i}.png"
        bpy.ops.render.render(write_still=True)
    print("  potret", n, "muka")


INTIP = os.environ.get("INTIP", os.path.join(AKAR, "bukti", "intip"))
PANDANG = lambda j=3.6, z=.0: [((0, -j, z + .25 * j), (0, 0, z)), ((j * .98, -.1, z + .12 * j), (0, 0, z)), ((j * .62, -j * .72, z + .32 * j), (0, 0, z)), ((-j * .6, j * .72, z + .35 * j), (0, 0, z))]


def jalankan(nama, lapis, klips, tekstur=1024, arah=None, pandang=None, mutu=84, lensa=60):
    """Isi `__main__` tiap berkas musuh: `-- intip` memotret pahatannya saja."""
    if "intip" in sys.argv:
        q = [int(a) for a in sys.argv[sys.argv.index("--"):] if a.isdigit()]
        v = pandang or PANDANG()
        potret(lapis, os.path.join(INTIP, nama), [v[i] for i in q] if q else v, lensa=lensa)
    else:
        pasang_satwa(nama, lapis, klips, tekstur, arah, mutu)
