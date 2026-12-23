"""Raka: anak penjaga lentera; udeng, baju lusuh bertambal, sarung kotak."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from manusia import *

p = Pahat("raka")
p.ao = .28
K, U = np.array((0, -.018, .792)), .163
for n, i, q in [("akar", None, (0, 0, .45)), ("dada", "akar", (0, .005, .57)), ("leher", "dada", (0, .008, .725)), ("kepala", "leher", (0, -.002, .79)), ("rahang", "kepala", (0, -.02, .82)),
                ("bahuL", "dada", (.088, .008, .695)), ("sikuL", "bahuL", (.165, -.085, .645)), ("tanganL", "sikuL", (.187, -.205, .782)), ("lentera", "tanganL", (.19, -.236, .795)),
                ("bahuR", "dada", (-.088, .008, .695)), ("sikuR", "bahuR", (-.138, .02, .575)), ("tanganR", "sikuR", (-.145, -.055, .475)),
                ("kain1", "akar", (0, .0, .36)), ("kain2", "kain1", (0, .0, .24)), ("kakiL", "akar", (.05, .005, .30)), ("kakiR", "akar", (-.05, .005, .30)), ("ujung", "kepala", (0, -.05, .955))]:
    p.sendi(n, i, q)
W = Wajah(p, K, U, kulit="#9e6f50", bibir="#9a5546", alis="#17100d", iris="#40240f", anak=1, senyum=.35)
NILA, GADING_, MERAH_, LUSUH_ = rgb("#263d6b"), rgb("#e8dcc0"), rgb("#96302a"), rgb("#a58d68")


def kotak_sarung(P, L):
    return lipit(P, .8, 26) * .5 + tenun(P)


def warna_sarung(P, L, N, ao, h):
    u, v = L[:, 0] / .052, L[:, 2] / .052
    f = lambda x: np.abs(x - np.round(x))
    c = np.tile(NILA, (len(P), 1))
    c = lebur(c, MERAH_, .55 * ((np.floor(u) + np.floor(v)) % 2 == 0))
    for x in (u, v):
        c = lebur(c, GADING_, .62 * tangga(.075, .055, f(x)))
        c = lebur(c, rgb("#d9a441"), .5 * tangga(.03, .018, np.abs(f(x) - .16)))
    c = lebur(c, c * .7 + rgb("#6b5a44") * .3, tangga(.45, .7, awan(P * 14)))
    return c * (.9 + .2 * derau(P * 240)[:, None]), np.zeros(len(P)), np.full(len(P), .9)


def kain_baju(P, L):
    return lipit(P, 1.0, 24) * .55 + tenun(P)


def warna_baju(P, L, N, ao, h):
    c = lebur(LUSUH_ * .82, LUSUH_ * 1.12, awan(P * 16))
    c = lebur(c, rgb("#5b4a35"), .55 * tangga(.55, .75, awan(P * 9 + 5)) + .35 * tangga(.53, .46, P[:, 2]))
    x, z = P[:, 0] + .052, P[:, 2] - .555  # tambalan dengan jahitan
    q = np.maximum(np.abs(x + .12 * z), np.abs(z - .1 * x)) - .028
    depan = P[:, 1] < 0
    c = lebur(c, rgb("#6e4a35"), .95 * tangga(.001, -.001, q) * depan)
    j = (np.abs(q - .001) < .0016) & (np.sin((x + z) * 520) > 0) & depan
    c = lebur(c, GADING_, .9 * j)
    return c * (.92 + .16 * derau(P * 260)[:, None]), np.zeros(len(P)), np.full(len(P), .95)


def warna_udeng(P, L, N, ao, h):
    Q = (P - W.K) / W.u
    a = np.arctan2(Q[:, 0], -Q[:, 1])
    m = parang(a * .42, Q[:, 2], .15)
    c = lebur(rgb("#7c1f1c"), rgb("#e0b65a"), m * .85)
    return c * (.92 + .16 * derau(P * 260)[:, None]), np.zeros(len(P)), np.full(len(P), .85)


kayu = lambda c1, c2: (lambda P, L: .0006 * (gurat(P * np.array((120, 120, 14), F), 2) - .5), lambda P, L, N, ao, h: (lebur(rgb(c1), rgb(c2), awan(P * np.array((90, 90, 12), F))), np.zeros(len(P)), np.full(len(P), .6)))
p.bahan.update(sarung=(kotak_sarung, warna_sarung), baju=(kain_baju, warna_baju), udeng=(lambda P, L: lipit(P, .9, 30) * .5 + tenun(P), warna_udeng), kayu=kayu("#2c1a10", "#5e3d22"),
               api=(None, lambda P, L, N, ao, h: (lebur(rgb("#ff9a2e"), rgb("#fff0b0"), tangga(.6, .2, np.abs(L[:, 2]) / .04)), np.full(len(P), .95), np.full(len(P), .4))),
               rambut=rambut(p, W, "#0e0a09", "#3a2c24", lambda Q: np.stack([Q[:, 0] * 1.2, Q[:, 1] * 1.2, np.full(len(Q), -.7)], 1), .42, .020))
# kaki
for n, s in (("L", 1), ("R", -1)):
    p.rantai([(s * .048, .005, .32), (s * .050, -.004, .20), (s * .050, .014, .11), (s * .050, .012, .045)], [.044, .036, .034, .022], "kaki" + n, "kulit", .012)
    p.elips((s * .053, -.022, .022), (.027, .060, .020), "kaki" + n, "kulit", .018)
    p.elips((s * .050, .028, .020), (.022, .022, .020), "kaki" + n, "kulit", .014)
    for i in range(5):
        p.rantai([(s * (.035 + .0095 * i), -.062 + .003 * i, .017), (s * (.034 + .0105 * i), -.086 + .006 * i, .012)], [.0085 - .0006 * i, .0088 - .0009 * i], "kaki" + n, "kulit", .005)
# sarung, digulung di pinggang
rok(p, [(.135, .112, .094, 0, .004), (.24, .108, .090, 0, .003), (.36, .104, .084, 0, .002), (.478, .092, .070, 0, .002)], ["kain2", "kain1", "akar"], "sarung", .004, 9, .055)
rok(p, [(.128, .102, .084, 0, .004), (.19, .096, .078, 0, .003), (.21, .02, .02, 0, .003)], ["kain2", "kain2"], "sarung", .003, 9, .055, kurang=True)
p.rantai([(-.02, -.078, .47), (.02, -.086, .42), (.035, -.096, .33), (.028, -.102, .20)], [.014, .022, .020, .014], ["akar", "kain1", "kain2"], "sarung", .025)
p.cincin((0, .002, .474), .078, .017, "akar", "sarung", .008, np.diag((1.15, .92, 1)), pipih=.8)
# baju longgar
rok(p, [(.445, .108, .086, 0, .002), (.50, .101, .078, 0, .002), (.58, .096, .072, 0, .004), (.655, .098, .068, 0, .006), (.700, .075, .056, 0, .008)], ["akar", "akar", "dada", "dada"], "baju", .02, 7, .05, geser=.6)
rok(p, [(.440, .099, .077, 0, .002), (.475, .092, .070, 0, .002), (.482, .02, .02, 0, .002)], ["akar", "akar"], "baju", .003, 7, .05, geser=.6, kurang=True)
p.rantai([(-.082, .008, .694), (0, .010, .712), (.082, .008, .694)], [.034, .042, .034], "dada", "baju", .025)
for n, s in (("L", 1), ("R", -1)):
    b, e, t = (np.array(p.tulang[p.no[x + n]][2]) for x in ("bahu", "siku", "tangan"))
    m = b * .30 + e * .70
    p.rantai([b, m], [.040, .042], "bahu" + n, "baju", .02)
    p.rantai([b * .2 + e * .8, m + (e - b) * .22], [.034, .046], "bahu" + n, "baju", .004, kurang=True)
    p.rantai([b, e], [.026, .0225], "bahu" + n, "kulit", .002)
    p.rantai([e, e * .6 + t * .4, t], [.0225, .0225, .0155], "siku" + n, "kulit", .010)
p.rantai([(0, .010, .70), (0, .006, .80)], [.029, .0265], "leher", "kulit", .012)
p.rantai([(-.040, -.020, .722), (-.022, -.056, .690), (0, -.064, .648)], [.0062, .0062, .005], "dada", "baju", .004)
p.rantai([(.040, -.020, .722), (.022, -.056, .690), (0, -.064, .648)], [.0062, .0062, .005], "dada", "baju", .004)
tangan(p, "tanganL", p.tulang[p.no["tanganL"]][2], (.05, -1, .25), (.0, .25, 1), 1, .052, tekuk=(1.35, 1.4, 1.4, 1.4))
tangan(p, "tanganR", p.tulang[p.no["tanganR"]][2], (.04, -.35, -1), (-1, -.1, .1), -1, .052, tekuk=(.35, .4, .45, .5))
# lentera kayu berkaca hangat
c = np.array((.19, -.24, .70))
p.rantai([c + (0, 0, .105), c + (0, 0, .070)], [.0035, .0035], "lentera", "kayu", 0)
p.cincin(c + (0, 0, .096), .012, .0032, "lentera", "kayu", 0, poros((1, 0, 0)))
p.rantai([c + (0, 0, .066), c + (0, 0, .046)], [.012, .044], "lentera", "kayu", .004)
p.kotak(c + (0, 0, -.052), (.040, .040, .008), "lentera", "kayu", 0, bulat=.004)
p.kotak(c + (0, 0, -.002), (.030, .030, .044), "lentera", "api", 0, bulat=.014)
for a, b in ((1, 1), (1, -1), (-1, 1), (-1, -1)):
    p.rantai([c + (a * .034, b * .034, -.048), c + (a * .034, b * .034, .042)], [.0048, .0048], "lentera", "kayu", 0)
for z in (.018, -.022):
    for a in (0, 1, 2, 3):
        d = np.array((math.cos(a * math.pi / 2), math.sin(a * math.pi / 2), 0))
        o = np.array((-d[1], d[0], 0))
        p.rantai([c + d * .034 - o * .034 + (0, 0, z), c + d * .034 + o * .034 + (0, 0, z)], [.0026, .0026], "lentera", "kayu", 0)
# rambut dan udeng
tudung(p, W.q(0, .09, .64), np.array((.395, .455, .40)) * U, W.q(0, -.48, .38), np.array((.315, .42, .33)) * U, "kepala", "rambut", .012 * U)
for i in range(9):
    x = -.27 + i * .0675
    p.rantai([W.q(x, -.30 + abs(x) * .4, .80), W.q(x * 1.12 + .02, -.372 + abs(x) * .45, .72), W.q(x * 1.2 + .035, -.345 + abs(x) * .55, .645 - .03 * (i % 3))], [.013, .010, .002], "kepala", "rambut", .004)
R = putar(.13)
p.cincin(W.q(0, .035, .80), .355 * U, .055 * U, "kepala", "udeng", .004, R @ np.diag((1, 1, 1)), pipih=.62)
p.cincin(W.q(0, .045, .865), .325 * U, .055 * U, "kepala", "udeng", .004, putar(-.05), pipih=.62)
p.elips(W.q(0, .07, .90), np.array((.31, .33, .10)) * U, "kepala", "udeng", .008)
p.elips(W.q(0, -.40, .86), np.array((.085, .055, .06)) * U, "kepala", "udeng", .006)
p.rantai([W.q(.0, -.38, .88), W.q(-.03, -.36, 1.06), W.q(.02, -.31, 1.24)], [.072 * U, .085 * U, .010 * U], "ujung", "udeng", .006, pipih=((0, 1, 0), 2.4))
for s in (-1, 1):
    p.rantai([W.q(s * .03, -.42, .86), W.q(s * .14, -.41, .80), W.q(s * .20, -.375, .70)], [.035 * U, .042 * U, .012 * U], "kepala", "udeng", .004, pipih=((0, 1, 0), 2.0))


# ---------- gerak
def diam(t):
    w = math.tau * t
    n, g = math.sin(2 * w), math.sin(w + .7)
    return {"geser": (.003 * g, 0, .002 * n), "akar": (0, .015 * g, .02 * g), "dada": (.022 * n, -.02 * g, .02 * g), "leher": (-.012 * n, .01 * g, 0), "kepala": (-.10 + .04 * math.sin(w * 1 + 2), .035 * g, .16 * math.sin(w)), "rahang": (.02, 0, 0),
            "bahuL": (.03 * n, .02 * g, .02 * g), "sikuL": (.02 * n, 0, 0), "lentera": (.09 * math.sin(2 * w - .8), .07 * math.sin(2 * w + .4), 0), "bahuR": (.03 * g, .03 * n, 0), "sikuR": (-.04 + .04 * g, 0, 0), "tanganR": (.06 * g, 0, 0),
            "kain1": (.012 * math.sin(2 * w), .012 * g, 0), "kain2": (.03 * math.sin(2 * w - .7), .02 * math.sin(w - .5), 0), "ujung": (.05 * math.sin(2 * w - 1), .06 * g, 0)}


def serang(t):
    """Mengangkat lentera setinggi-tingginya, menahan, lalu menurunkannya."""
    a = kunci(t, [(0, 0), (.08, -.10), (.34, 1.04), (.44, 1), (.82, 1), (1, 0)])
    g = math.sin(t * math.tau * 5) * .05 * max(a, 0)
    return {"geser": (0, 0, .012 * a), "akar": (-.03 * a, 0, 0), "dada": (-.09 * a, -.07 * a, .05 * a), "kepala": (-.20 * a, 0, -.10 * a), "rahang": (.12 * max(a, 0), 0, 0), "bahuL": (-.95 * a, -.15 * a, -.12 * a), "sikuL": (.45 * a, 0, 0), "tanganL": (.42 * a, 0, 0),
            "lentera": (.06 * a + g + .25 * kunci(t - .06, [(0, 0), (.2, -.8), (.36, .9), (.5, -.35), (.62, .12), (.74, 0)]), g * .6, 0), "bahuR": (.12 * a, .22 * a, 0), "sikuR": (-.35 * a, 0, 0), "kain2": (-.05 * a, 0, 0)}


def raung(t):
    """Berteriak memanggil naganya, badan condong ke depan."""
    a = kunci(t, [(0, 0), (.16, -.4), (.34, 1), (.74, .95), (1, 0)])
    g = math.sin(t * 70) * .010 * max(a, 0)
    return {"akar": (.05 * a, 0, 0), "dada": (.06 * a, g, 0), "leher": (-.08 * a, 0, 0), "kepala": (-.20 * a + g, 0, 0), "rahang": (.42 * max(a, 0), 0, 0), "bahuL": (-.35 * a, 0, 0), "sikuL": (.15 * a, 0, 0), "tanganL": (.2 * a, 0, 0),
            "lentera": (.25 * math.sin(t * math.tau * 3) * abs(a), 0, 0), "bahuR": (-.9 * max(a, 0), .25 * a, 0), "sikuR": (-1.1 * max(a, 0), 0, .25 * max(a, 0)), "kain2": (.05 * a, 0, 0)}


GERAK = lambda: [klip(p, "diam", 6, 12, diam), klip(p, "serang", 4.0, 16, serang), klip(p, "raung", 2.6, 16, raung)]
if __name__ == "__main__":
    if "intip" in sys.argv:
        intip(p, .0036, os.path.join(AKAR, "trailer", "intip", p.nama), [((.75, -2.6, .75), (0, 0, .52)), ((.14, -.62, .90), (.0, 0, .885))], (760, 760))
    else:
        panggang(p, 12000, .0031, 2048, .0010, .018, perbesar(.79, 2.6), GERAK())
