"""Kepala, tangan, dan kain untuk tokoh manusia. Satuan kepala: tinggi dagu ke ubun-ubun = 1."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pahat import *


class Wajah:
    def __init__(s, p, K, u, kulit="#b57a50", bibir="#8f4a3c", alis="#1c1310", iris="#3a2213", tua=0.0, anak=0.0, perempuan=0.0, senyum=0.0, tulang=("kepala", "rahang"), kedip=0.0, es=False):
        s.p, s.K, s.u, s.tua, s.anak = p, np.array(K, F), F(u), tua, anak
        s.kulit, s.bibir, s.alis, s.iris, s.es, s.pr = rgb(kulit), rgb(bibir), rgb(alis), rgb(iris), es, perempuan
        k, r = tulang
        q = lambda x, y, z: s.K + np.array((x, y, z), F) * s.u
        E = lambda c, r3, t, b, kk, **o: p.elips(q(*c), np.array(r3, F) * s.u, t, b, kk * u, **o)
        T = lambda c, r3, t, b, kk, **o: p.rantai([q(*x) for x in c], [x * u for x in r3], t, b, kk * u, **o)
        s.q, s.E, s.T = q, E, T
        b = 1.0 + .20 * anak + .06 * perempuan  # mata anak lebih besar
        s.b, L = b, .012 * anak
        E((0, .04, .64), (.335, .42, .365), k, "kulit", 0)
        E((0, -.10, .43), (.265 + L, .28, .38), k, "kulit", .14)
        w = .200 - .02 * perempuan
        T([(-w - .02, .02, .33), (-w * .74, -.13, .185), (-w * .42, -.21, .118), (0, -.255, .085 + .015 * anak), (w * .42, -.21, .118), (w * .74, -.13, .185), (w + .02, .02, .33)], [.07, .074, .080, .086, .080, .074, .07], k, "kulit", .16)
        E((0, -.300, .078 + .012 * anak), (.078, .062, .054), r, "kulit", .09)
        E((0, -.335, .215), (.130, .062, .085), k, "kulit", .08)
        for x in (-1, 1):
            E((x * .175, -.225, .355 - .02 * anak), (.085 + 2 * L, .085 + L, .080 + 2 * L), k, "kulit", .10)
            E((x * .125, -.215, .215), (.100, .085 + L, .105), k, "kulit", .12)
            T([(x * .04, -.352, .575), (x * .13, -.350, .592), (x * .225, -.265, .560)], [.020, .024 - .008 * perempuan - .006 * anak, .016], k, "kulit", .07)
            E((x * .330, .05, .44), (.026, .066, .098), k, "kulit", .015, R=putar(z=x * .35))
            E((x * .358, .025, .45), (.018, .036, .055), k, "kulit", .012, kurang=True)
        # hidung
        z0, y0 = .012 * anak, .016 * anak
        T([(0, -.350, .525), (0, -.385 + y0, .43), (0, -.440 + y0, .345 + z0)], [.022, .025 - .003 * perempuan, .036 - .004 * perempuan], k, "kulit", .035)
        for x in (-1, 1):
            E((x * (.043 - .004 * perempuan), -.396 + y0, .322 + z0), (.027, .032, .024), k, "kulit", .014)
            E((x * .021, -.418 + y0, .300 + z0), (.012, .020, .012), k, "kulit", .008, kurang=True)
        # rongga lalu kelopak yang membungkus bola mata, dengan bukaan berbentuk badam
        Rm = .060 * b
        for x in (-1, 1):
            c = np.array((x * .142, -.292, .490 - .01 * anak))
            E(tuple(c + (x * .006, -.075, .0)), (.092 * b, .058, .056 * b), k, "kulit", .035, kurang=True)
            hu = (.030 if not es else .026) * b * (1 - .30 * tua) - kedip * .2
            hl, lw = .021 * b * (1 - .25 * tua), .066 * b
            pusat = (s.K + c.astype(F) * s.u).astype(F)

            def kelopak(P, pusat=pusat, x=x, hu=hu, hl=hl, lw=lw):
                Q = (P - pusat) / s.u
                dx, dz = Q[:, 0] * x, Q[:, 2]
                m = np.clip(1 - (dx / lw) ** 2, 0, 1)
                dz = dz - .10 * dx
                buka = np.maximum(np.maximum(dz - hu * m ** .75, -hl * m - dz), np.abs(dx) - lw)
                kulit = np.linalg.norm(Q * np.array((.94, 1, .98), F), axis=1) - (Rm + .0125 + .004 * tangga(0, .02, dz))
                return np.maximum(np.maximum(kulit, -buka * .85), Q[:, 1] - .02) * s.u
            e = (Rm + .03) * s.u
            p.fungsi(kelopak, pusat - e, pusat + e, k, "kelopak", .020 * u)
            E(tuple(c), [Rm] * 3, k, "mata", 0)
        z = .019 * senyum
        T([(-.096, -.362, .212 + 2 * z), (-.066, -.386, .217 + z), (-.026, -.402, .224), (0, -.403, .218), (.026, -.402, .224), (.066, -.386, .217 + z), (.096, -.362, .212 + 2 * z)], [.006, .0115, .0145, .0135, .0145, .0115, .006], k, "bibir", .010)
        T([(-.090, -.362, .206 + 2 * z), (-.056, -.386, .194 + .6 * z), (-.020, -.396, .187), (.020, -.396, .187), (.056, -.386, .194 + .6 * z), (.090, -.362, .206 + 2 * z)], [.005, .0135, .0185, .0185, .0135, .005], r, "bibir", .008)
        p.bahan.setdefault("kulit", (s.rinci_kulit, s.warna_kulit))
        p.bahan.setdefault("kelopak", (None, s.warna_kelopak))
        p.bahan.setdefault("mata", (None, s.warna_mata))
        p.bahan.setdefault("bibir", (lambda P, L: .0012 * (gurat((P - s.K) / s.u * np.array((38, 6, 6), F), 2) - .5) * s.u * 4, s.warna_bibir))

    def rinci_kulit(s, P, L):
        Q = (P - s.K) / s.u
        h = .004 * (awan(Q * 26, 2) - .5) * s.u
        if s.tua:
            x, z = np.abs(Q[:, 0]), Q[:, 2]
            wajah = tangga(.05, -.15, Q[:, 1]) * tangga(.44, .38, x) * tangga(-.1, .0, z) * tangga(1.0, .92, z)
            g = lambda d, l: np.exp(-(d / l) ** 2)
            dahi = tangga(.62, .68, z) * tangga(.24, .15, x) * np.maximum(np.sin(z * 92 + 3.5 * awan(Q * 5)), 0) ** 3
            sudut = tangga(.205, .225, x) * tangga(.32, .27, x) * tangga(.09, .04, np.abs(z - .49)) * np.maximum(np.sin(np.arctan2(z - .49, x - .15) * 24), 0) ** 2
            senyum = g(x - (.062 + .085 * tangga(.34, .17, z) ** .8), .010) * tangga(.12, .16, z) * tangga(.37, .33, z)
            kantung = g(np.hypot((x - .142) * .85, z - .492) - .072, .009) * (z < .47)
            sudutbibir = g(x - .105, .008) * tangga(.20, .17, z) * tangga(.07, .11, z)
            pipi = tangga(.6, .75, gurat(Q * np.array((13, 13, 7), F), 2)) * tangga(.42, .34, z) * (x > .1)
            h = h - s.tua * s.u * wajah * (.0065 * dahi + .0060 * sudut + .0085 * senyum + .0065 * kantung + .005 * sudutbibir + .003 * pipi) - s.tua * s.u * (1 - wajah) * .008 * tangga(.55, .75, gurat(Q * np.array((9, 9, 5), F), 2))
        return h

    def _alis(s, x, z):
        x = np.abs(x)
        t = np.clip((x - .045) / .19, 0, 1)
        return np.abs(z - (.590 + .006 * s.anak + .018 * np.sin(t * 2.9) - .018 * t)) / (.019 - .011 * t), (x > .045) & (x < .24)

    def warna_kulit(s, P, L, N, ao, h):
        Q = (P - s.K) / s.u
        c = lebur(s.kulit * .82, s.kulit * 1.12, awan(Q * 5))
        c = lebur(c, s.kulit * .72, .5 * tangga(.58, .75, awan(Q * 30, 2)) * (1 + s.tua) * .6)
        wajah = (np.abs(Q[:, 0]) < .42) & (Q[:, 1] < .1) & (Q[:, 2] > -.05) & (Q[:, 2] < 1)
        dekat = lambda x, y, z, r: np.exp(-((np.abs(Q[:, 0]) - x) ** 2 + (Q[:, 1] - y) ** 2 + (Q[:, 2] - z) ** 2) / r ** 2)
        merah = np.clip(.55 * dekat(.18, -.3, .35, .09) + .4 * dekat(0, -.45, .33, .05) + .4 * dekat(.34, .05, .42, .08), 0, .6) * (1 - .5 * s.tua)
        c = lebur(c, s.kulit * np.array((1.25, .62, .55), F) if not s.es else rgb("#8fb7ff"), merah)
        c = lebur(c, s.kulit * .5, np.clip((.30 + .25 * s.tua) * dekat(.142, -.36, .46, .065) * wajah, 0, .5))
        d, ada = s._alis(Q[:, 0], Q[:, 2] + .006 * (derau(Q * np.array((90, 20, 50), F)) - .5))
        g = np.stack([Q[:, 0] * 60 + np.abs(Q[:, 0]) * 0, Q[:, 2] * 95 - np.abs(Q[:, 0]) * 70, Q[:, 0] * 0], 1)
        c = lebur(c, s.alis, wajah * ada * tangga(1.25, .45, d) * (.35 + .65 * tangga(.15, .5, derau(g))) * (Q[:, 1] < -.15))
        return c * (.78 + .22 * ao[:, None]), np.zeros(len(P)) + (.10 if s.es else 0), np.full(len(P), .55 if not s.es else .28)

    def warna_kelopak(s, P, L, N, ao, h):
        Q = (P - s.K) / s.u
        dx, dz = (np.abs(Q[:, 0]) - .142), Q[:, 2] - .49 + .01 * s.anak
        r = np.sqrt(np.maximum((Q[:, 1] + .292) ** 2, 0) + dx * dx + dz * dz)
        c = lebur(s.kulit * .92, s.kulit * np.array((.80, .60, .56), F), .5 * tangga(.08, .03, np.abs(dz)))
        dalam = tangga(.0715 * s.b, .066 * s.b, r)  # tepi bukaan: bulu mata di atas, merah muda di bawah
        c = lebur(c, np.where((dz > 0)[:, None], s.alis * .5, s.kulit * np.array((.85, .55, .50), F)), dalam * .95)
        return c, np.zeros(len(P)), np.full(len(P), .5)

    def warna_mata(s, P, L, N, ao, h):
        R = np.linalg.norm(L[:, :3], axis=1) + 1e-6
        x, z = L[:, 0] / R, L[:, 2] / R
        r = np.sqrt(x * x + z * z)
        serat = derau(np.stack([np.arctan2(z, x) * 14, r * 6, r * 0], 1))
        c = lebur(rgb("#efe6da"), rgb("#cda28f"), tangga(.6, 1, r) * .7)
        i = lebur(s.iris * 2.1, s.iris * .9, tangga(.2, .5, r) * .8 + .2 * serat)
        c = lebur(c, i, tangga(.60, .56, r))
        c = lebur(c, s.iris * .25, tangga(.48, .57, r) * tangga(.63, .58, r))
        c = lebur(c, rgb("#050304"), tangga(.27, .23, r))
        c = lebur(c, np.ones(3, F), tangga(.13, .08, np.hypot(x + .20, z - .24)))
        return c, np.full(len(P), .7) * tangga(.56, .5, r) * tangga(.2, .26, r) if s.es else np.zeros(len(P)), np.full(len(P), .08)

    def warna_bibir(s, P, L, N, ao, h):
        Q = (P - s.K) / s.u
        g = tangga(.108, .088, np.abs(Q[:, 0])) * tangga(.046, .030, np.abs(Q[:, 2] - .205))
        c = lebur(s.kulit, s.bibir, np.clip(g + .25, 0, 1))
        return lebur(c, s.bibir * .35, tangga(.55, .25, ao)), np.zeros(len(P)), np.full(len(P), .38)


def rambut(p, W, warna, warna2, arah, kasar=.45, alur=.020):
    """Helai rambut: alur halus sejajar `arah(Q)` (vektor satuan per titik, satuan kepala)."""
    def koor(P):
        Q = (P - W.K) / W.u
        D = satuan(arah(Q)).astype(F)
        a = satuan(np.cross(D, np.array((.31, .87, .39), F)))
        b = np.cross(D, a)
        return np.stack([(Q * a).sum(1) * 44, (Q * b).sum(1) * 44, (Q * D).sum(1) * 1.8], 1) + .8 * awan(Q * 3)[:, None]
    f = lambda P, L: alur * W.u * (gurat(koor(P), 2) - .55)

    def w(P, L, N, ao, h):
        g = gurat(koor(P) * 1.6, 2)
        c = lebur(rgb(warna), rgb(warna2), tangga(.45, .8, g))
        return c * (.5 + .5 * ao[:, None]), np.zeros(len(P)), np.full(len(P), kasar)
    return f, w


def tangan(p, n, t, arah, atas, s, u, bahan="kulit", tekuk=(.5, .5, .5, .5), jempol=1.0, tl=None):
    """Telapak dan lima jari. `arah` ke ujung jari, `atas` punggung tangan, `tekuk` lengkung tiap jari."""
    t, a, o = np.array(t, float), satuan(np.array(arah, float)), np.array(atas, float)
    o = satuan(o - a * (o @ a))
    k = np.cross(a, o) * s
    tl = tl or n
    p.elips(t + a * .42 * u, np.array((.36, .17, .46)) * u, tl, bahan, .12 * u, np.stack([k, o, a], 1))
    for i, (x, l) in enumerate(((.27, .78), (.09, .88), (-.09, .82), (-.26, .64))):
        q, d, ph = t + a * .80 * u + k * x * u, a.copy(), [t + a * .55 * u + k * x * .9 * u]
        ph.append(q)
        for j, f in enumerate((.42, .33, .25)):
            b = tekuk[i] * (.55 if j == 0 else 1.0)
            d = satuan(d * math.cos(b) - o * math.sin(b))
            ph.append(ph[-1] + d * l * f * u)
        p.rantai(ph, [.10 * u, .098 * u, .088 * u, .078 * u, .058 * u], tl, bahan, .035 * u)
    q = t + a * .22 * u + k * .26 * u
    d = satuan(k * .8 + a * .75 - o * .5 * jempol)
    p.rantai([q, q + d * .34 * u, q + d * .34 * u + satuan(d + a * .6 - o * .6 * jempol) * .32 * u], [.13 * u, .105 * u, .07 * u], tl, bahan, .05 * u)


def lipit(P, kuat=1.0, f=9):
    """Lipatan kain yang jatuh."""
    return kuat * (.010 * (awan(P * np.array((f, f, f * .28), F) + 3, 3) - .5) + .0045 * (gurat(P * np.array((f * 2.1, f * 2.1, f * .5), F), 2) - .5))


def tenun(P, f=170):
    return .0006 * (np.sin(P[:, 2] * f * 2) * np.sin((P[:, 0] + P[:, 1]) * f * 2))


def helai(warna, warna2, u, rapat=34, alur=.02, kasar=.4, pijar=0.0):
    """Rambut pada `rantai`: alur mengikuti panjang pipa."""
    def koor(L):
        r = np.maximum(L[:, 4], .01) / u
        return np.stack([np.cos(L[:, 3]) * r * rapat, np.sin(L[:, 3]) * r * rapat, L[:, 2] / u * 1.6], 1)
    f = lambda P, L: alur * u * (gurat(koor(L), 2) - .55)

    def w(P, L, N, ao, h):
        g = gurat(koor(L) * 1.5, 2)
        c = lebur(rgb(warna), rgb(warna2), tangga(.45, .8, g))
        return c * (.5 + .5 * ao[:, None]), pijar * tangga(.6, .85, g), np.full(len(P), kasar)
    return f, w


def rok(p, T, tulang, bahan, k=.004, n=0, dalam=0.0, kurang=False, geser=0.0):
    """Kain melingkar: T = [(z, rx, ry, cx, cy)] dari bawah ke atas, `n` lipatan sedalam `dalam` di tepi bawah."""
    T = np.array(T, F)
    z, rx, ry, cx, cy = T.T
    tl = [p.no[t] for t in (tulang if isinstance(tulang, (list, tuple)) else [tulang] * (len(T) - 1))]

    def f(P):
        q = lambda y: np.interp(P[:, 2], z, y)
        x, y, a, b = P[:, 0] - q(cx), P[:, 1] - q(cy), q(rx), q(ry)
        if n:
            h = np.arctan2(x / a, -y / b) + geser
            w = np.interp(P[:, 2], [z[0], z[-1]], [1, .15])
            m = 1 + dalam * w * (np.sin(h * n) * .7 + .3 * np.sin(h * (n * 2 + 1) + 1.3))
            a, b = a * m, b * m
        d = (np.sqrt((x / a) ** 2 + (y / b) ** 2) - 1) * np.minimum(a, b)
        return np.maximum(d, np.maximum(z[0] - P[:, 2], P[:, 2] - z[-1]))

    def tb(P):
        return np.array(tl)[np.clip(np.searchsorted(z, P[:, 2]) - 1, 0, len(tl) - 1)]
    tb.semua, tb.ruas = set(tl), (np.stack([cx, cy, z], 1), np.minimum(rx, ry), tl)

    def lokal(P):
        q = lambda y: np.interp(P[:, 2], z, y)
        x, y, a, b = P[:, 0] - q(cx), P[:, 1] - q(cy), q(rx), q(ry)
        h = np.arctan2(x / a, -y / b)
        return np.stack([h * (a + b) / 2, x * 0, P[:, 2], h, (a + b) / 2], 1).astype(F)
    m = 1 + dalam
    p.fungsi(f, ((cx - rx * m).min(), (cy - ry * m).min(), z[0]), ((cx + rx * m).max(), (cy + ry * m).max(), z[-1]), tb, bahan, k, kurang, lokal)


def parang(u, v, lebar=.046):
    """Parang: pita miring berisi lidah api; keluarannya 0 sogan tua, 1 gading."""
    a, b = (u + v) / 1.414 / lebar, (u - v) / 1.414 / lebar
    t = a - np.floor(a)
    s = b * 2.1 + np.floor(a) * .5
    lidah = np.abs(t - .5 - .17 * np.sin(math.tau * s)) - (.085 + .05 * np.cos(math.tau * s))
    titik = np.hypot(np.abs(t) - .02, (s * 2 - np.round(s * 2)) * .28) - .055
    garis = np.minimum(np.abs(t - .11), np.abs(t - .89)) - .018
    return np.clip(tangga(.02, -.02, np.minimum(np.minimum(lidah, titik), garis)), 0, 1)


def kristal(daftar):
    """Bilah kristal bersegi: (pangkal, arah, sisi, panjang, lebar, tebal, tulang, warna, pijar)."""
    P, N, W, E, I, T = [], [], [], [], [], []
    for c, a, s, l, w, t, b, warna, e in daftar:
        c, a = np.array(c, float), satuan(np.array(a, float))
        s = satuan(np.array(s, float) - a * (np.array(s, float) @ a))
        o = np.cross(a, s)
        for q0, q1, x in ((0, .34, 0), (.34, .78, 1), (.78, 1, 2)):
            R = lambda q, x: [c + a * l * q + s * w * x + o * 0, c + a * l * q + o * t * x, c + a * l * q - s * w * x, c + a * l * q - o * t * x]
            r = {0: .35, .34: 1, .78: .62, 1: .02}
            A, B = R(q0, r[q0]), R(q1, r[q1])
            for k in range(4):
                f = [A[k], A[(k + 1) % 4], B[(k + 1) % 4], B[k]]
                n = np.cross(f[1] - f[0], f[2] - f[0])
                n = satuan(n)
                if n @ (sum(f) / 4 - (c + a * l * (q0 + q1) / 2)) < 0:
                    n = -n
                j = len(P)
                P.extend(f)
                N.extend([n] * 4)
                g = [q0, q0, q1, q1]
                W.extend([lebur(rgb(warna) * .55, rgb(warna) * 1.1, x) for x in g])
                E.extend([e * (1 - .6 * x) for x in g])
                I.extend([j, j + 1, j + 2, j, j + 2, j + 3])
                T.extend([b] * 4)
    m = len(P)
    Tt, B = np.zeros((m, 4), np.uint8), np.zeros((m, 4), np.uint8)
    Tt[:, 0], B[:, 0] = T, 255
    return dict(P=np.array(P), N=np.array(N), W=np.clip(np.array(W), 0, 1), U=np.zeros((m, 2)), bahan=np.full(m, 2), pijar=np.array(E), I=np.array(I), C=np.ones(m), T=Tt, B=B)


def tudung(p, c, r, c2, r2, tulang, bahan, k):
    """Rambut kepala: elips luar dikurangi bukaan wajah, tanpa menyentuh wajahnya."""
    c, r, c2, r2 = (np.array(x, F) for x in (c, r, c2, r2))

    def el(P, c, r):
        a, b = np.linalg.norm((P - c) / r, axis=1), np.linalg.norm((P - c) / (r * r), axis=1)
        return a * (a - 1) / np.maximum(b, 1e-6)
    f = lambda P: -smin(-el(P, c, r), el(P, c2, r2), .06 * r[0])
    p.fungsi(f, c - r, c + r, tulang, bahan, k)


if __name__ == "__main__":  # kepala saja: blender -P manusia.py -- raka
    n = sys.argv[-1]
    q = Pahat(n)
    q.ao = 1.6
    q.sendi("kepala", None, (0, 0, 0))
    q.sendi("rahang", "kepala", (0, 0, .1))
    o = dict(raka=dict(kulit="#a96c44", bibir="#9a5546", alis="#17100d", iris="#40240f", anak=1, senyum=.35), wulan=dict(kulit="#a87350", bibir="#8a5245", alis="#b9b2a8", iris="#33200f", tua=1.0, perempuan=1, senyum=.8, kedip=.02),
             kidungbeku=dict(kulit="#c3d6ee", bibir="#5d7fb8", alis="#dff1ff", iris="#4fc8ff", perempuan=1, es=True, senyum=.2))[n]
    Wajah(q, (0, 0, 0), 1, **o)
    intip(q, .0095, os.path.join(AKAR, "trailer", "intip", "k_" + n), [((.45, -2.9, .60), (0, 0, .48))], (560, 640), 12)
