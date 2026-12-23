"""Kidung Beku: penyanyi yang membeku bersama lagunya; mahkota, sayap, dan gaunnya dari es."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from manusia import *

p = Pahat("kidungbeku")
p.ao = .8
K, U = np.array((0, -.05, .60)), .285
for n, i, q in [("akar", None, (0, .02, .02)), ("dada", "akar", (0, .02, .22)), ("leher", "dada", (0, .0, .50)), ("kepala", "leher", (0, -.02, .60)), ("rahang", "kepala", (0, -.03, .66)),
                ("kain1", "akar", (0, .03, -.10)), ("kain2", "kain1", (0, .06, -.42)), ("kain3", "kain2", (0, .14, -.76)),
                ("ramB1", "kepala", (0, .10, .72)), ("ramB2", "ramB1", (0, .22, .42)), ("ramB3", "ramB2", (0, .30, .08)), ("ramB4", "ramB3", (0, .36, -.26))]:
    p.sendi(n, i, q)
for n, s in (("L", 1), ("R", -1)):
    p.sendi("bahu" + n, "dada", (s * .175, .01, .42))
    p.sendi("siku" + n, "bahu" + n, (s * .37, -.04, .30) if s > 0 else (s * .36, -.06, .24))
    p.sendi("tangan" + n, "siku" + n, (s * .47, -.26, .47) if s > 0 else (s * .52, -.24, .14))
    for j, q in enumerate(((s * .13, .06, .70), (s * .22, .12, .44), (s * .28, .16, .14), (s * .32, .20, -.12))):
        p.sendi(f"ram{n}{j + 1}", f"ram{n}{j}" if j else "kepala", q)
    p.sendi("sayapA" + n, "dada", (s * .09, .12, .40))
    p.sendi("ujungA" + n, "sayapA" + n, (s * .52, .26, .74))
    p.sendi("sayapB" + n, "dada", (s * .08, .13, .26))

W = Wajah(p, K, U, kulit="#a9c0de", bibir="#5d7fb8", alis="#dff1ff", iris="#4fc8ff", perempuan=1, es=True, senyum=.2)
BIRU, PUTIH_, TUA_ = rgb("#9fd2f2"), rgb("#f3fbff"), rgb("#28508a")


def sutra(P, L):
    """Gaun es: lipatan panjang dan bunga embun beku."""
    s = sel(np.stack([L[:, 0] * 11, L[:, 2] * 11, L[:, 0] * 0], 1))[0]
    return lipit(P, 1.0, 8) + .0035 * tangga(.42, .5, np.abs(np.sin(s * 9)))


def warna_sutra(P, L, N, ao, h):
    t = tangga(.05, -.95, P[:, 2])
    c = lebur(rgb("#274f8c"), rgb("#7fb9dc"), t)
    c = lebur(c, PUTIH_, .5 * tangga(.45, .75, awan(P * np.array((9, 9, 3), F))) * (.3 + .7 * t))
    q = np.stack([L[:, 0] * 15, L[:, 2] * 15, L[:, 0] * 0], 1)
    a, b = sel(q)
    embun = tangga(.10, .03, b - a) * tangga(.45, .65, awan(P * 5 + 3))
    c = lebur(c, rgb("#d8f6ff"), embun * .8)
    return c, .35 * embun * t + .12 * tangga(-.6, -1.05, P[:, 2]), np.full(len(P), .28)


def kemben(P, L):
    u, v = L[:, 0] / .042, P[:, 2] / .042
    f = lambda x: np.abs(x - np.round(x))
    return .007 * tangga(.1, .4, 1 - 2.2 * f(u + .5 * np.round(v)) - 1.6 * f(v)) + .3 * lipit(P, 1, 10)


def warna_kemben(P, L, N, ao, h):
    c = lebur(rgb("#1d3f7c"), rgb("#cfeeff"), tangga(.001, .006, h))
    return c, .35 * tangga(.003, .007, h), np.full(len(P), .3)


p.bahan.update(sutra=(sutra, warna_sutra), kemben=(kemben, warna_kemben), rambut=rambut(p, W, "#b9d8ef", "#f0f9ff", lambda Q: np.stack([Q[:, 0] * .9, np.full(len(Q), .55), -.35 - .5 * (Q[:, 1] + .2)], 1), .34, .006),
               helai=helai("#c2def2", "#eaf6fd", U, 42, .007, .34, 0.0))
# leher, dada, pinggang
p.rantai([(0, .02, .44), (0, .0, .56), (0, -.01, .66)], [.078, .062, .075], ["leher", "kepala"], "kulit", .05)
p.elips((0, .03, .33), (.165, .115, .16), "dada", "kulit", .05)
p.rantai([(-.165, .015, .425), (0, .01, .455), (.165, .015, .425)], [.052, .06, .052], "dada", "kulit", .05)
for s in (-1, 1):
    p.elips((s * .072, -.055, .325), (.078, .072, .075), "dada", "kemben", .035)
    p.rantai([(s * .03, -.055, .452), (s * .14, -.03, .478)], [.012, .012], "dada", "kulit", .02)
rok(p, [(.02, .125, .10, 0, .02), (.12, .118, .092, 0, .02), (.24, .142, .112, 0, .015), (.335, .160, .120, 0, .01)], ["akar", "akar", "dada"], "kemben", .02)
rok(p, [(-1.10, .42, .36, 0, .22), (-.78, .33, .29, 0, .14), (-.42, .25, .22, 0, .07), (-.10, .195, .165, 0, .03), (.05, .132, .108, 0, .02)], ["kain3", "kain2", "kain1", "akar"], "sutra", .03, 13, .10)
rok(p, [(-1.12, .37, .31, 0, .22), (-.86, .25, .22, 0, .16), (-.7, .02, .02, 0, .13)], ["kain3", "kain2"], "sutra", .02, kurang=True)
p.cincin((0, .02, .045), .128, .024, "akar", "kemben", .008, pipih=.7)
for n, s in (("L", 1), ("R", -1)):
    b, e, t = (np.array(p.tulang[p.no[x + n]][2]) for x in ("bahu", "siku", "tangan"))
    p.rantai([b, b * .5 + e * .5, e], [.056, .046, .037], "bahu" + n, "kulit", .03)
    p.rantai([e, e * .65 + t * .35, t], [.037, .040, .026], "siku" + n, "kulit", .012)
    a = satuan(t - e)
    p.cincin(b * .45 + e * .55, .048, .014, "bahu" + n, "kemben", .006, poros(e - b), pipih=.6)
    p.cincin(e * .15 + t * .85, .033, .013, "siku" + n, "kemben", .006, poros(a), pipih=.6)
    if s > 0:  # ngruji: telapak menghadap keluar, jari lurus ke atas
        tangan(p, "tangan" + n, t, (.12, -.10, 1), (.15, 1, .1), s, .115, tekuk=(.10, .06, .10, .2))
    else:  # ngithing: jari tengah bertemu jempol
        tangan(p, "tangan" + n, t, (-.75, -.6, .18), (-.1, .3, 1), s, .115, tekuk=(.25, .85, .45, .2))
# rambut panjang yang melayang
tudung(p, W.q(0, .09, .66), np.array((.405, .47, .42)) * U, W.q(0, -.50, .40), np.array((.29, .40, .40)) * U, "kepala", "rambut", .012 * U)
rng = np.random.default_rng(5)
for i in range(16):
    a = -1.25 + 2.5 * i / 15
    m = "ramB" if abs(a) < .55 else ("ramL" if a > 0 else "ramR")
    B = [np.array(p.tulang[p.no[f"{m}{j}"]][2]) for j in (1, 2, 3, 4)]
    g = np.array((math.sin(a) * (.05 if m == "ramB" else .02), 0, 0))
    T = [W.q(math.sin(a) * .36, .10 + .32 * math.cos(a), .72)]
    for j in range(4):
        T.append(B[j] * (.6 if j == 0 else 1) + (T[0] * .4 if j == 0 else 0) + g * (1 + j) + rng.normal(size=3) * (.012 + .016 * j))
    T.append(T[-1] + (T[-1] - T[-2]) * (.7 + .5 * rng.random()) + rng.normal(size=3) * .04)
    p.rantai(T, [.05, .05, .042, .034, .024, .006], ["kepala", f"{m}1", f"{m}2", f"{m}3", f"{m}4"], "helai", .018)
for s in (-1, 1):
    p.rantai([W.q(s * .05, -.29, .90), W.q(s * .27, -.24, .80), W.q(s * .40, -.08, .52), W.q(s * .43, -.05, .15), W.q(s * .40, -.10, -.25)], [.018, .026, .026, .02, .005], ["kepala", "kepala", "kepala", "kepala"], "helai", .014)


def es(p):
    d = []
    q = lambda *a: W.q(*a)
    # mahkota: kipas bilah es dengan permata di dahi
    for i in range(9):
        a = (i - 4) / 4 * 1.05
        l = (.34 + .34 * math.cos(a * 1.3)) * U * (1.15 if i % 2 == 0 else .85)
        d.append((q(math.sin(a) * .40, -.30 * math.cos(a) + .06, .84), (math.sin(a) * .62, -.10, 1), (math.cos(a), math.sin(a), 0), l * 1.25, .036, .020, p.no["kepala"], "#bfeaff", .5))
    d.append((q(0, -.40, .72), (0, -.12, 1), (1, 0, 0), .085, .020, .016, p.no["kepala"], "#59d0ff", 1.0))
    for n, s in (("L", 1), ("R", -1)):
        d.append((q(s * .362, .01, .37), (0, 0, -1), (1, 0, 0), .10, .012, .012, p.no["kepala"], "#8fe2ff", .6))
        o = np.array((s * .09, .12, .40))
        for i in range(10):  # sayap atas: bilah panjang mengipas
            f = i / 9
            h = 1.22 - 1.42 * f
            a = np.array((s * math.cos(h), .30 + .12 * f, math.sin(h)))
            l = 1.02 - .36 * abs(f - .32) - .22 * f
            m = "sayapA" + n
            d.append((o + a * (.05 + .06 * f), a, (-s * math.sin(h), 0, math.cos(h)), l * .56, .050, .016, p.no[m], "#7fc4ec", .25))
            d.append((o + a * l * .44, a, (-s * math.sin(h), 0, math.cos(h)), l * .74, .062, .014, p.no["ujungA" + n if f < .75 else m], "#c5ecff", .55))
        o = np.array((s * .08, .13, .26))
        for i in range(6):  # sayap bawah
            f = i / 5
            h = -.28 - .85 * f
            a = np.array((s * math.cos(h), .42, math.sin(h)))
            d.append((o + a * .06, a, (-s * math.sin(h), 0, math.cos(h)), .74 - .20 * f, .052, .014, p.no["sayapB" + n], "#a5dbf7", .4))
        for i in range(3):  # bilah di bahu
            d.append((np.array((s * (.15 + .035 * i), .03, .455 - .012 * i)), (s * (.5 + .3 * i), .25, 1), (1, 0, 0), .15 - .025 * i, .022, .016, p.no["bahu" + n], "#bfeaff", .35))
    for i in range(15):  # tepi gaun pecah menjadi serpih
        a = i / 15 * math.tau
        d.append(((math.sin(a) * .36, .22 - math.cos(a) * .31, -1.02), (math.sin(a) * .35, -.25 * math.cos(a) + .18, -1), (math.cos(a), math.sin(a), 0), .17 + .13 * (i * 7 % 5) / 4, .045, .018, p.no["kain3"], "#b9e6fb", .45))
    return kristal(d)


p.tambahan.append(es)


# ---------- gerak
def alir(w, k):
    r = {}
    for i, m in enumerate(("ramB", "ramL", "ramR")):
        for j in range(4):
            r[f"{m}{j + 1}"] = (k * (.04 + .03 * j) * math.sin(w - j * .8 + i * .7), k * (.03 + .03 * j) * math.sin(w - j * .8 + i * 1.9 + 1), 0)
    for j in range(3):
        r[f"kain{j + 1}"] = (k * (.03 + .03 * j) * math.sin(w - .9 - j * .8), k * (.02 + .02 * j) * math.sin(w - j * .7 + .5), 0)
    return r


def diam(t):
    w = math.tau * t
    n, g = math.sin(w), math.sin(w + 1.3)
    k = .30 * math.sin(2 * w)
    r = alir(w, 1) | {"geser": (0, 0, .035 * math.sin(2 * w - 1.1)), "akar": (.02 * n, .02 * g, 0), "dada": (.03 * g, -.02 * n, .05 * n), "leher": (.03 * n, .04 * g, 0), "kepala": (.04 * g, .07 * n, .09 * math.sin(w + 2.2)), "rahang": (.05 + .05 * n, 0, 0),
                      "bahuL": (.07 * n, .05 * g, .06 * n), "sikuL": (.06 * g, 0, .10 * n), "tanganL": (.10 * math.sin(w - 1), .12 * n, 0), "bahuR": (.06 * g, .06 * n, -.05 * g), "sikuR": (.05 * n, 0, .10 * g), "tanganR": (.12 * math.sin(w - .8), .10 * g, 0)}
    for m, s in (("L", 1), ("R", -1)):
        r["sayapA" + m] = (0, -s * k, s * (.10 + .4 * k))
        r["ujungA" + m] = (0, -s * .30 * math.sin(2 * w - .9), s * .12 * math.sin(2 * w - .9))
        r["sayapB" + m] = (0, -s * .22 * math.sin(2 * w - .6), s * .10 * math.sin(2 * w - .6))
    return r


def serang(t):
    a = kunci(t, [(0, 0), (.34, 1), (.42, 1.05), (.54, -.9), (.7, -.7), (1, 0)])
    m = kunci(t, [(0, 0), (.38, .3), (.5, 1), (.78, .8), (1, 0)])
    b, f = max(a, 0), max(-a, 0)
    r = {"geser": (0, .06 * a, .03 * b), "akar": (-.10 * a, 0, 0), "dada": (-.20 * a, 0, 0), "leher": (-.06 * a, 0, 0), "kepala": (-.10 * a, 0, 0), "rahang": (.42 * m, 0, 0),
         "bahuL": (.35 * b - .55 * f, -.35 * b, .35 * b - .30 * f), "sikuL": (-.35 * b + .55 * f, 0, -.2 * f), "tanganL": (.45 * f, 0, 0),
         "bahuR": (-.55 * b - .85 * f, .55 * b, -.45 * b + .30 * f), "sikuR": (-.5 * b + .2 * f, 0, .2 * f), "tanganR": (-.5 * b + .3 * f, 0, 0)}
    for m_, s in (("L", 1), ("R", -1)):
        r["sayapA" + m_] = (0, -s * .45 * a, s * (.35 * b - .55 * f))
        r["ujungA" + m_] = (0, -s * .35 * kunci(t - .05, [(0, 0), (.34, 1), (.54, -1), (.7, -.6), (.95, 0)]), 0)
        r["sayapB" + m_] = (0, -s * .3 * a, s * -.3 * f)
    for j in range(3):
        r[f"kain{j + 1}"] = (.12 * a, 0, 0)
    return r


def raung(t):
    """Nyanyian: kepala menengadah, kedua tangan terbuka, sayap merekah."""
    a = kunci(t, [(0, 0), (.18, -.25), (.36, 1), (.8, 1), (1, 0)])
    g = math.sin(t * 60) * .012 * max(a, 0)
    r = {"akar": (-.05 * a, 0, 0), "dada": (-.16 * a, g, 0), "leher": (-.14 * a, 0, 0), "kepala": (-.26 * a, g, 0), "rahang": (.55 * max(a, 0) + g * 2, 0, 0), "geser": (0, 0, .06 * a),
         "bahuL": (.2 * a, .15 * a, .30 * a), "sikuL": (.3 * a, .5 * a, 0), "tanganL": (.3 * a, .3 * a, 0), "bahuR": (.1 * a, .45 * a, -.25 * a), "sikuR": (-.5 * a, -.3 * a, 0), "tanganR": (-.5 * a, 0, 0)}
    for m, s in (("L", 1), ("R", -1)):
        r["sayapA" + m] = (0, -s * (.28 * a + 2 * g), s * .10 * a)
        r["ujungA" + m] = (0, -s * (.20 * a + 3 * g), 0)
        r["sayapB" + m] = (0, s * .25 * a, 0)
    for i, m in enumerate(("ramB", "ramL", "ramR")):
        for j in range(4):
            r[f"{m}{j + 1}"] = (.10 * a + g * j, 0, (i - 1) * 0)
    return r


GERAK = lambda: [klip(p, "diam", 5, 16, diam), klip(p, "serang", 2.0, 20, serang), klip(p, "raung", 3.0, 20, raung)]
if __name__ == "__main__":
    if "intip" in sys.argv:
        intip(p, .0085, os.path.join(AKAR, "trailer", "intip", p.nama), [((1.4, -5.6, .3), (0, 0, .02)), ((.22, -1.25, .80), (0, 0, .76))], (760, 760))
    else:
        panggang(p, 15000, .0072, 2048, .0018, .035, perbesar(.57, 2.4), GERAK())
