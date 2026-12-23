"""Akar Murka: beringin tua yang digerakkan gelap; badannya anyaman akar, tajuknya masih hijau."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pahat import *

p = Pahat("akarmurka")
p.ao = 1.1
rng = np.random.default_rng(11)
for n, i, q in [("akar", None, (0, 0, -.75)), ("perut", "akar", (0, 0, -.35)), ("dada", "perut", (0, .02, .1)), ("kepala", "dada", (0, .02, .42)), ("rahang", "dada", (0, -.12, .12)),
                ("tajukL", "kepala", (.28, .05, .72)), ("tajukR", "kepala", (-.28, .05, .72)), ("tajukB", "kepala", (0, .2, .78))]:
    p.sendi(n, i, q)
for n, s in (("L", 1), ("R", -1)):
    p.sendi("bahu" + n, "dada", (s * .3, .02, .3))
    p.sendi("siku" + n, "bahu" + n, (s * .82, -.02, .34 if s > 0 else .18))
    p.sendi("tangan" + n, "siku" + n, (s * 1.08, -.5, .02 if s > 0 else -.22))
    for j in range(4):
        b = np.array(p.tulang[p.no["tangan" + n]][2])
        p.sendi(f"jari{n}{j}", "tangan" + n, b + (s * (.09 - .07 * j), -.12, -.05 + .02 * (j % 2)))
        p.sendi(f"kuku{n}{j}", f"jari{n}{j}", b + (s * (.15 - .115 * j), -.30, -.09))

KULIT1, KULIT2, BARA = rgb("#5a4634"), rgb("#2a1f18"), rgb("#ffb02e")


def kulit(P, L):
    """Alur kulit kayu mengikuti arah serat tiap akar."""
    r = np.maximum(L[:, 4], .02)
    q = np.stack([np.cos(L[:, 3]) * r * 26, np.sin(L[:, 3]) * r * 26, L[:, 2] * 4.2], 1) + 1.2 * (awan(P * 4)[:, None] - .5)
    g = gurat(q, 3)
    return .034 * np.clip(r / .12, .3, 1) * (g - .62) + .010 * (awan(P * 12) - .5)


def warna_kulit(P, L, N, ao, h):
    c = lebur(KULIT2, KULIT1, tangga(-.010, .010, h))
    c = lebur(c, rgb("#8b7760"), .6 * tangga(.004, .014, h) * tangga(.4, .7, awan(P * 6)))
    c = lebur(c, rgb("#4e5a26"), .85 * tangga(.4, .85, N[:, 2] + .9 * (awan(P * 5) - .5)) * tangga(.4, .6, awan(P * 9 + 3)))
    b = tangga(-.012, -.019, h) * tangga(.52, .66, awan(P * 2.4 + 6)) * tangga(-.9, .1, P[:, 2])
    c = lebur(c, BARA, b * .9)
    return c, b * .8, .92 - .1 * awan(P * 20)


def warna_rongga(P, L, N, ao, h):
    d = tangga(-.10, .08, P[:, 1] + .20)
    c = lebur(rgb("#120805"), rgb("#ff6a12"), d * tangga(.3, .7, awan(P * 9)))
    return c, .55 * d, np.full(len(P), 1.)


def warna_mata(P, L, N, ao, h):
    r = np.sqrt(L[:, 0] ** 2 + L[:, 2] ** 2) / .055
    c = lebur(rgb("#fff0a8"), BARA, tangga(.0, .6, r))
    return lebur(c, rgb("#d9480f"), tangga(.6, 1, r)), np.full(len(P), .95), np.full(len(P), .4)


p.bahan = dict(kulit=(kulit, warna_kulit), rongga=(None, warna_rongga), mata=(None, warna_mata))

# ---------- batang: anyaman akar yang terpilin
p.rantai([(0, 0, -.95), (0, .02, -.4), (0, .03, .1), (0, .04, .5), (0, .06, .75)], [.30, .25, .30, .26, .16], ["akar", "perut", "dada", "kepala"], "kulit", 0)
for i in range(11):
    a = i / 11 * math.tau + .1
    T, R = [], []
    for j in range(7):
        z = -1.0 + j * .285
        r = [.44, .31, .27, .31, .33, .27, .2][j]
        h = a + .62 * math.sin(j * .7 + i) * .5 + j * .22
        T.append((math.cos(h) * r, math.sin(h) * r * .92 + .02, z))
        R.append([.10, .088, .075, .078, .08, .07, .05][j] * (.75 + .5 * rng.random()))
    p.rantai(T, R, ["akar", "akar", "perut", "dada", "dada", "kepala"], "kulit", .045)
# akar penyangga menjalar di tanah
for i in range(10):
    a = i / 10 * math.tau + .3
    T, h, r = [np.array([math.cos(a) * .22, math.sin(a) * .22, -.62])], a, .3
    for j in range(5):
        h += .5 * (rng.random() - .5)
        T.append(T[-1] + np.array([math.cos(h) * r, math.sin(h) * r, [-.22, -.14, -.05, .02, -.04][j]]))
        r *= .86
    p.rantai(T, [.13, .115, .088, .06, .036, .012], "akar", "kulit", .06)
# ---------- wajah
for s in (-1, 1):
    p.rantai([(s * .02, -.33, .30), (s * .12, -.375, .385), (s * .25, -.28, .47), (s * .31, -.14, .5)], [.05, .075, .065, .03], "kepala", "kulit", .05)
    p.elips((s * .135, -.36, .275), (.09, .11, .07), "kepala", "rongga", .03, putar(y=s * -.35), kurang=True)
    p.elips((s * .13, -.27, .275), (.055, .055, .055), "kepala", "mata", 0)
    p.rantai([(s * .05, -.35, .19), (s * .16, -.355, .19), (s * .25, -.26, .24)], [.035, .045, .03], "kepala", "kulit", .03)
    p.rantai([(s * .04, -.36, .14), (s * .18, -.33, .12), (s * .29, -.2, .02), (s * .27, -.16, -.12)], [.04, .05, .05, .04], "dada", "kulit", .03)
p.rantai([(0, -.33, .36), (0, -.42, .2), (.02, -.4, .15)], [.045, .06, .04], "kepala", "kulit", .05)
p.elips((0, -.33, .01), (.2, .2, .115), "dada", "rongga", .03, kurang=True)
p.rantai([(-.24, -.18, -.06), (-.12, -.32, -.12), (.1, -.33, -.13), (.25, -.18, -.05)], [.05, .06, .062, .045], "rahang", "kulit", .03)
for x, z0, z1, b in ((-.15, .10, -.01, "dada"), (-.08, .11, .0, "dada"), (.0, .105, .03, "dada"), (.07, .11, -.02, "dada"), (.145, .1, .0, "dada"), (-.12, -.1, .0, "rahang"), (-.035, -.11, -.02, "rahang"), (.05, -.11, .0, "rahang"), (.13, -.1, -.01, "rahang")):
    y = -.335 + abs(x) * .55
    p.rantai([(x, y, z0), (x * .97, y - .02, (z0 + z1) / 2), (x * .95, y, z1)], [.03, .02, .003], b, "kulit", .012)
for i in range(7):  # janggut akar
    x = -.2 + i * .066
    T = [np.array((x, -.3 + abs(x) * .5, -.12))]
    for j in range(3):
        T.append(T[-1] + (.03 * (rng.random() - .5), .02 * (rng.random() - .3), -.10 - .05 * rng.random()))
    p.rantai(T, [.03, .024, .017, .006], "rahang", "kulit", .02)
# ---------- lengan
for n, s in (("L", 1), ("R", -1)):
    b, e, t = (np.array(p.tulang[p.no[x + n]][2]) for x in ("bahu", "siku", "tangan"))
    for i in range(4):
        q = lambda c, r, f: c + r * np.array([0 if abs(s) < 0 else math.sin(f) * .35, math.cos(f), math.sin(f)])
        f = i / 4 * math.tau
        p.rantai([q(b * (.4, 1, .9), .10, f), q(b * .6 + e * .4 + (0, 0, .08), .085, f + .8), q(e, .07, f + 1.7), q(e * .5 + t * .5 + (s * .05, 0, .02), .065, f + 2.6), q(t, .045, f + 3.3)],
                 [.10, .085, .075, .068, .052], ["bahu" + n, "bahu" + n, "siku" + n, "siku" + n], "kulit", .04)
    p.elips(t + (0, -.04, -.01), (.12, .11, .08), "tangan" + n, "kulit", .06)
    for j in range(4):
        a, k = (np.array(p.tulang[p.no[f"{x}{n}{j}"]][2]) for x in ("jari", "kuku"))
        p.rantai([t, a, k, k + (s * (.02 - .02 * j), -.13, -.13)], [.05, .042, .034, .004], ["tangan" + n, f"jari{n}{j}", f"kuku{n}{j}"], "kulit", .02)
    for i in range(3):  # ranting patah di bahu
        a = b * .8 + e * .2 + (s * .06 * i, .06 * (i - 1), .08)
        p.rantai([a, a + (s * .06, .05 * (i - 1), .16 + .05 * i), a + (s * .16, .07 * (i - 1), .26 + .06 * i)], [.035, .022, .005], "bahu" + n, "kulit", .03)
# ---------- dahan tajuk
DAHAN = []
for i in range(9):
    a = i / 9 * math.tau + .2
    n = "tajukB" if math.sin(a) > .5 else ("tajukL" if math.cos(a) > 0 else "tajukR")
    u = np.array([math.cos(a), math.sin(a) * .85, 0])
    T = [np.array((0, .05, .6)) + u * .1, np.array((0, .05, .82)) + u * .3, np.array((0, .06, .98 + .1 * rng.random())) + u * (.55 + .12 * rng.random()), np.array((0, .06, 1.12 + .22 * rng.random())) + u * (.78 + .15 * rng.random())]
    p.rantai(T, [.085, .066, .042, .014], ["kepala", n, n], "kulit", .05)
    DAHAN.append((n, T))


def daun(p):
    """Ribuan helai daun dan akar gantung sebagai lembar tipis."""
    r = np.random.default_rng(3)
    P, N, W, I, T, Kode = [], [], [], [], [], []

    def lembar(c, u, v, n, w1, w2, t):
        k = len(P)
        P.extend([c, c + u * .5 + v * .5, c + u, c + u * .5 - v * .5])
        N.extend([n] * 4)
        W.extend([w1, lebur(w1, w2, .5), w2, lebur(w1, w2, .5)])
        I.extend([k, k + 1, k + 2, k, k + 2, k + 3])
        T.extend([t] * 4)
    pusat = []
    for n, D in DAHAN:
        for q, s in ((D[2], .30), (D[3], .27), ((D[1] + D[2]) / 2 + (0, 0, .12), .25), (D[2] * (.55, .55, 1) + (0, 0, .26), .30)):
            pusat.append((n, q, s))
    hijau = [rgb(x) for x in ("#27401a", "#3c5a20", "#58772a", "#7d9437", "#a08a2c")]
    for n, q, s in pusat:
        for _ in range(105):
            a = satuan(r.normal(size=3) * (1, 1, .75))
            c = q + a * s * (.55 + .5 * r.random()) * (1, 1, .62)
            n0 = satuan(a + r.normal(size=3) * .35 + (0, 0, .35))
            u = satuan(np.cross(n0, r.normal(size=3))) - (0, 0, .35)
            l = .075 + .06 * r.random()
            v = satuan(np.cross(n0, u)) * l * .55
            t = np.clip((c[2] - .75) / .75 + .25 * r.normal(), 0, 1)
            w = lebur(hijau[int(r.integers(0, 2))], hijau[int(r.integers(2, 5 if r.random() < .12 else 4))], t)
            lembar(c, u * l, v, n0, w * .8, w * 1.15, p.no[n])
    for n, D in DAHAN:
        for _ in range(9):
            t = r.random()
            c = D[1] * (1 - t) + D[3] * t + r.normal(size=3) * .04
            L, x = .35 + .6 * r.random(), r.random() * 3
            for j in range(4):
                a, b = c + (.02 * math.sin(x + j), .02 * math.cos(x + j), -L * j / 4), c + (.02 * math.sin(x + j + 1), .02 * math.cos(x + j + 1), -L * (j + 1) / 4)
                w = .011 * (1 - j / 4.6)
                k = len(P)
                for s in ((w, 0, 0), (0, w, 0)):
                    k = len(P)
                    P.extend([a - s, a + s, b + np.array(s) * .7, b - np.array(s) * .7])
                    N.extend([satuan(np.array((.3, -.8, .4)))] * 4)
                    W.extend([rgb("#4a3a2a")] * 2 + [rgb("#6a5a40")] * 2)
                    I.extend([k, k + 1, k + 2, k, k + 2, k + 3])
                    T.extend([p.no[n]] * 4)
    m = len(P)
    B = np.zeros((m, 4), np.uint8)
    B[:, 0] = 255
    Tt = np.zeros((m, 4), np.uint8)
    Tt[:, 0] = T
    P = np.array(P)
    dalam = np.clip(np.min([np.linalg.norm((P - q) / (s, s, s * .7), axis=1) for _, q, s in pusat], 0), 0, 1)
    return dict(P=P, N=np.array(N), W=np.clip(np.array(W), 0, 1), U=np.zeros((m, 2)), bahan=np.ones(m), pijar=np.zeros(m), I=np.array(I), C=.35 + .65 * dalam, T=Tt, B=B)


p.tambahan.append(daun)


# ---------- gerak
def jari(r, n, a):
    for j in range(4):
        r[f"jari{n}{j}"] = (a, 0, 0)
        r[f"kuku{n}{j}"] = (a * 1.2, 0, 0)
    return r


def diam(t):
    w = math.tau * t
    n, g = math.sin(w), math.sin(w + 1.2)
    r = {"perut": (.02 * n, .025 * g, .03 * g), "dada": (.03 * g, .03 * n, .05 * n), "kepala": (.04 * n, .03 * g, .08 * math.sin(w + 2)), "rahang": (.06 + .06 * g, 0, 0),
         "tajukL": (.03 * g, .05 * n, 0), "tajukR": (.03 * n, .05 * g, 0), "tajukB": (.04 * math.sin(w + 2.5), .03 * n, 0),
         "bahuL": (.06 * n, .09 * g, .05 * n), "sikuL": (.10 * math.sin(w - .7), 0, .06 * g), "tanganL": (.14 * math.sin(w - 1.3), 0, 0), "bahuR": (.06 * g, -.09 * n, -.05 * g), "sikuR": (.10 * math.sin(w + .4), 0, 0), "tanganR": (.14 * math.sin(w - .2), 0, 0)}
    jari(r, "L", .16 * math.sin(w - 1.8))
    return jari(r, "R", .16 * math.sin(w - .9))


def serang(t):
    a = kunci(t, [(0, 0), (.36, 1), (.44, 1.05), (.56, -.75), (.64, -.65), (.8, -.6), (1, 0)])
    b = kunci(t, [(0, 0), (.36, -.55), (.56, 1), (.8, .85), (1, 0)])
    m = kunci(t, [(0, 0), (.3, .4), (.5, 1), (.8, .5), (1, 0)])
    r = {"geser": (0, -.05 * b, 0), "perut": (.16 * b, 0, 0), "dada": (.30 * b, 0, 0), "kepala": (-.12 * b, 0, 0), "rahang": (.42 * m, 0, 0)}
    for n, s in (("L", 1), ("R", -1)):
        r["bahu" + n] = (-1.05 * max(a, 0) + .5 * max(-a, 0), -s * .75 * max(a, 0), s * .35 * max(-a, 0))
        r["siku" + n] = (-.7 * max(a, 0) + .35 * max(-a, 0), 0, s * -.35 * max(a, 0))
        r["tangan" + n] = (-.45 * max(a, 0) + .5 * max(-a, 0), 0, 0)
        jari(r, n, -.35 * max(a, 0) + .45 * max(-a, 0))
    for i, n in enumerate(("tajukL", "tajukR", "tajukB")):
        r[n] = (.18 * kunci(t - .05, [(0, 0), (.36, .8), (.58, -1), (.7, .5), (.82, -.2), (1, 0)]), .05 * (i - 1) * a, 0)
    return r


def raung(t):
    a = kunci(t, [(0, 0), (.22, -.35), (.38, 1), (.78, 1), (1, 0)])
    g = a * math.sin(t * 90) * .02
    r = {"perut": (-.08 * a, g, 0), "dada": (-.20 * a, g, 0), "kepala": (-.14 * a + g, 0, g), "rahang": (.6 * max(a, 0) + 2 * g, 0, 0), "tajukL": (g * 3, .14 * a, 0), "tajukR": (g * 3, -.14 * a, 0), "tajukB": (-.12 * a + g * 3, 0, 0)}
    for n, s in (("L", 1), ("R", -1)):
        r["bahu" + n] = (-.25 * a, -s * .55 * a, -s * .25 * a)
        r["siku" + n] = (-.55 * a, 0, -s * .3 * a)
        r["tangan" + n] = (-.35 * a, 0, 0)
        jari(r, n, -.35 * a + 3 * g)
    return r


GERAK = lambda: [klip(p, "diam", 6, 12, diam), klip(p, "serang", 2.4, 20, serang), klip(p, "raung", 2.8, 20, raung)]
if __name__ == "__main__":
    if "intip" in sys.argv:
        intip(p, .0135, os.path.join(AKAR, "trailer", "intip", p.nama), [((1.6, -6.4, .5), (0, 0, .15)), ((.6, -2.2, .35), (0, 0, .2))], (760, 760))
    else:
        panggang(p, 15000, .0105, 2048, .003, .05, dekatkan((0, -.3, .15), .32, .28), GERAK())
