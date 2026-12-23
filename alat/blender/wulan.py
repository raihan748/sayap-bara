"""Nenek Wulan: kebaya, jarik parang, selendang, sanggul bertusuk konde, dan tongkat."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from manusia import *

p = Pahat("wulan")
p.ao = .28
K, U = np.array((0, -.105, .760)), .150
for n, i, q in [("akar", None, (0, .01, .43)), ("dada", "akar", (0, -.01, .55)), ("leher", "dada", (0, -.05, .70)), ("kepala", "leher", (0, -.085, .755)), ("rahang", "kepala", (0, -.105, .785)),
                ("bahuL", "dada", (.092, -.035, .665)), ("sikuL", "bahuL", (.158, -.045, .548)), ("tanganL", "sikuL", (.160, -.165, .535)), ("tongkat", "tanganL", (.166, -.20, .54)),
                ("bahuR", "dada", (-.092, -.035, .665)), ("sikuR", "bahuR", (-.158, -.03, .555)), ("tanganR", "sikuR", (-.085, -.145, .548)),
                ("kain1", "akar", (0, .01, .32)), ("kain2", "kain1", (0, .008, .17)), ("sel1", "dada", (-.082, -.10, .56)), ("sel2", "sel1", (-.082, -.125, .42)), ("kakiL", "akar", (.045, .0, .10)), ("kakiR", "akar", (-.045, .0, .10))]:
    p.sendi(n, i, q)
W = Wajah(p, K, U, kulit="#9b7156", bibir="#8a5245", alis="#b9b2a8", iris="#33200f", tua=1.0, perempuan=1, senyum=.8, kedip=.06)
KEBAYA_, EMAS_, MERAH_ = rgb("#6d1f38"), rgb("#d9a441"), rgb("#8f2a26")


def warna_jarik(P, L, N, ao, h):
    m = parang(L[:, 0], L[:, 2], .040)
    c = lebur(lebur(rgb("#2e1a10"), rgb("#6b4022"), awan(P * 20)), rgb("#e6d3a6"), m * .92)
    return c * (.92 + .16 * derau(P * 260)[:, None]), np.zeros(len(P)), np.full(len(P), .85)


def brokat(P, L):
    a, b = sel(P * 52, .7)
    return lipit(P, .8, 24) * .5 + .0011 * tangga(.45, .25, a) + tenun(P) * .5


def warna_kebaya(P, L, N, ao, h):
    a, b = sel(P * 26, .5)
    q = P * 26
    bunga = tangga(.30, .22, a * (1.0 + .22 * np.sin(np.arctan2(q[:, 2] - np.round(q[:, 2]), q[:, 0] - np.round(q[:, 0])) * 5)))
    c = lebur(KEBAYA_ * .8, KEBAYA_ * 1.25, awan(P * 14))
    c = lebur(c, rgb("#c98a5a"), bunga * .75)
    tepi = tangga(.400, .392, P[:, 2]) + tangga(.012, .009, np.abs(P[:, 0])) * (P[:, 1] < -.05) * (P[:, 2] < .69)
    c = lebur(c, EMAS_, np.clip(tepi, 0, 1) * (.55 + .4 * (np.sin(P[:, 0] * 420) * np.sin(P[:, 2] * 420) > 0)))
    return c * (.92 + .16 * derau(P * 260)[:, None]), np.zeros(len(P)), np.full(len(P), .7)


def warna_selendang(P, L, N, ao, h):
    s = L[:, 2] / .030
    f = s - np.floor(s)
    c = lebur(rgb("#7a201d"), rgb("#2a1520"), (np.floor(s) % 2)[:, None][:, 0] * .8)
    c = lebur(c, EMAS_, tangga(.12, .07, np.abs(f - .5)) * .85)
    return c * (.9 + .2 * derau(P * 260)[:, None]), np.zeros(len(P)), np.full(len(P), .85)


polos = lambda a, b, k: (None, lambda P, L, N, ao, h: (lebur(rgb(a), rgb(b), awan(P * 60)), np.zeros(len(P)), np.full(len(P), k)))
kayu = (lambda P, L: .0011 * (gurat(P * np.array((90, 90, 12), F), 2) - .5), lambda P, L, N, ao, h: (lebur(rgb("#2a170d"), rgb("#6e4526"), awan(P * np.array((90, 90, 10), F))), np.zeros(len(P)), np.full(len(P), .45)))
p.bahan.update(jarik=(lambda P, L: lipit(P, .7, 24) * .45 + tenun(P), warna_jarik), kebaya=(brokat, warna_kebaya), selendang=(lambda P, L: lipit(P, 1, 30) * .5 + tenun(P), warna_selendang), kayu=kayu, emas=polos("#b8812c", "#ffd982", .25),
               melati=polos("#efe9da", "#ffffff", .7), sandal=polos("#24140c", "#4a2f1d", .7),
               rambut=rambut(p, W, "#b9b3ab", "#ece8e1", lambda Q: np.array((0, .52, .62), F) - Q, .5, .011))
for n, s in (("L", 1), ("R", -1)):
    p.rantai([(s * .042, .012, .12), (s * .046, .008, .040)], [.030, .021], "kaki" + n, "kulit", .01)
    p.elips((s * .048, -.030, .026), (.026, .058, .018), "kaki" + n, "kulit", .015)
    for i in range(5):
        p.rantai([(s * (.031 + .009 * i), -.068 + .003 * i, .022), (s * (.030 + .010 * i), -.090 + .006 * i, .018)], [.0082, .0078 - .0007 * i], "kaki" + n, "kulit", .004)
    p.elips((s * .048, -.028, .006), (.032, .072, .009), "kaki" + n, "sandal", .002)
    p.rantai([(s * .024, -.046, .026), (s * .046, -.058, .043), (s * .072, -.040, .028)], [.007, .007, .007], "kaki" + n, "sandal", .002)
rok(p, [(.030, .088, .078, 0, .000), (.17, .098, .088, 0, .004), (.31, .112, .100, 0, .008), (.43, .104, .090, 0, .008)], ["kain2", "kain1", "akar"], "jarik", .004, 6, .02)
rok(p, [(.022, .080, .070, 0, .000), (.075, .076, .066, 0, .002), (.09, .02, .02, 0, .003)], ["kain2", "kain2"], "jarik", .002, 6, .02, kurang=True)
for i in range(4):  # wiru di muka
    x = .000 + i * .0135
    p.rantai([(x, -.088 - .002 * i, .42), (x + .002, -.098 - .003 * i, .28), (x + .006, -.088 - .003 * i, .12), (x + .010, -.084 - .004 * i, .036)], [.007, .008, .0085, .009], ["akar", "kain1", "kain2"], "jarik", .003, pipih=((1, 0, 0), .8))
# kebaya membungkuk ke depan
rok(p, [(.375, .122, .110, 0, .004), (.44, .112, .100, 0, .004), (.52, .096, .082, 0, -.008), (.60, .102, .084, 0, -.024), (.655, .100, .074, 0, -.036), (.695, .070, .052, 0, -.046)], ["akar", "akar", "dada", "dada", "dada"], "kebaya", .02, 8, .025)
rok(p, [(.368, .113, .101, 0, .004), (.402, .106, .094, 0, .004), (.41, .02, .02, 0, .004)], ["akar", "akar"], "kebaya", .003, 8, .025, kurang=True)
for s in (-1, 1):
    p.elips((s * .042, -.090, .585), (.044, .036, .042), "dada", "kebaya", .035)
p.rantai([(-.088, -.034, .664), (0, -.038, .688), (.088, -.034, .664)], [.034, .042, .034], "dada", "kebaya", .025)
for n, s in (("L", 1), ("R", -1)):
    b, e, t = (np.array(p.tulang[p.no[x + n]][2]) for x in ("bahu", "siku", "tangan"))
    p.rantai([b, b * .5 + e * .5, e, e * .22 + t * .78], [.036, .034, .030, .029], ["bahu" + n, "bahu" + n, "siku" + n], "kebaya", .014)
    p.rantai([e * .35 + t * .65, e * .15 + t * .85], [.018, .027], "siku" + n, "kebaya", .003, kurang=True)
    p.rantai([e, t], [.018, .0145], "siku" + n, "kulit", .001)
    p.cincin(e * .10 + t * .90, .0185, .0035, "siku" + n, "emas", 0, poros(t - e))
p.rantai([(0, -.045, .67), (0, -.085, .775)], [.0265, .0245], "leher", "kulit", .012)
for s in (-1, 1):
    p.rantai([(s * .034, -.055, .708), (s * .026, -.098, .668), (s * .010, -.112, .610)], [.006, .007, .006], "dada", "kebaya", .004)
for z, y in ((.60, -.113), (.565, -.108), (.53, -.098)):
    p.elips((0, y, z), (.0062, .005, .0062), "dada", "emas", 0)
tangan(p, "tanganL", p.tulang[p.no["tanganL"]][2], (.05, -1, .05), (.55, .1, .85), 1, .050, tekuk=(1.0, 1.05, 1.1, 1.15))
tangan(p, "tanganR", p.tulang[p.no["tanganR"]][2], (.75, -.55, .10), (-.35, -.6, .55), -1, .050, tekuk=(.45, .5, .55, .6))
p.rantai([(.190, -.225, .006), (.180, -.215, .28), (.170, -.205, .52), (.166, -.200, .64), (.160, -.180, .675), (.156, -.150, .668)], [.0085, .0092, .0105, .012, .013, .010], "tongkat", "kayu", .004)
# selendang di bahu kanan
S = [(-.066, .045, .40), (-.070, .040, .52), (-.074, .020, .625), (-.076, -.025, .708), (-.076, -.085, .672), (-.078, -.112, .59), (-.080, -.118, .50), (-.082, -.126, .40), (-.083, -.128, .30)]
p.rantai(S, [.030, .031, .032, .032, .032, .031, .030, .029, .027], ["dada"] * 5 + ["sel1", "sel1", "sel2"], "selendang", .002, pipih=((0, .96, .28), 3.2))
for i in range(6):
    x = -.107 + i * .0095
    p.rantai([(x, -.129, .280), (x, -.130, .250)], [.0028, .0024], "sel2", "emas", .001)
# rambut, sanggul, tusuk konde, melati
tudung(p, W.q(0, .09, .635), np.array((.385, .445, .40)) * U, W.q(0, -.50, .34), np.array((.325, .44, .365)) * U, "kepala", "rambut", .012 * U)
p.elips(W.q(0, .56, .60), np.array((.27, .20, .25)) * U, "kepala", "rambut", .006)
p.cincin(W.q(0, .60, .60), .18 * U, .075 * U, "kepala", "rambut", .004, poros((0, 1, .1)))
p.rantai([W.q(-.36, .62, .80), W.q(.34, .60, .42)], [.0032, .0024], "kepala", "emas", 0)
p.elips(W.q(-.40, .62, .82), (.0085, .0085, .0085), "kepala", "emas", .002)
for i in range(7):
    a = -.9 + i * .3
    p.elips(W.q(math.sin(a) * .30, .50, .62 + math.cos(a) * .27), (.0068, .0068, .0068), "kepala", "melati", .001)
for s in (-1, 1):
    p.elips(W.q(s * .362, .01, .345), (.0052, .0052, .0070), "kepala", "emas", .001)


# ---------- gerak
def diam(t):
    w = math.tau * t
    n, g = math.sin(2 * w), math.sin(w + .5)
    return {"geser": (.003 * g, 0, .0015 * n), "akar": (.0, .010 * g, .015 * g), "dada": (.020 * n, -.012 * g, .015 * g), "leher": (-.01 * n, 0, 0), "kepala": (-.14 + .035 * math.sin(w + 2), .03 * g, .13 * math.sin(w)), "rahang": (.012 + .012 * n, 0, 0),
            "bahuL": (.012 * n, 0, 0), "tongkat": (-.012 * n, 0, 0), "bahuR": (.02 * g, .015 * n, 0), "sikuR": (.03 * g, 0, 0), "tanganR": (.04 * n, 0, 0), "sel1": (.02 * n, .015 * g, 0), "sel2": (.05 * math.sin(2 * w - .8), .03 * math.sin(w - .4), 0),
            "kain1": (.006 * n, .006 * g, 0), "kain2": (.012 * math.sin(2 * w - .6), .010 * g, 0)}


def serang(t):
    """Mengulurkan tangan ke moncong naga, lalu mengusapnya."""
    a = kunci(t, [(0, 0), (.30, 1), (.84, 1), (1, 0)])
    u = math.sin((t - .3) * math.tau * 3.7) * kunci(t, [(0, 0), (.32, 0), (.42, 1), (.74, 1), (.84, 0), (1, 0)])
    return {"geser": (0, -.012 * a, 0), "akar": (.03 * a, 0, 0), "dada": (.05 * a, 0, .08 * a), "leher": (-.05 * a, 0, 0), "kepala": (-.12 * a, .06 * a, 0), "bahuR": (-1.25 * a + .06 * u, .10 * a, .28 * a), "sikuR": (.52 * a - .10 * u, 0, -1.02 * a), "tanganR": (-.45 * a + .16 * u, .5 * a, .2 * a), "sel2": (.05 * a, 0, 0)}


def raung(t):
    """Menunduk berdoa untuk yang pergi."""
    a = kunci(t, [(0, 0), (.35, 1), (.75, 1), (1, 0)])
    return {"dada": (.06 * a, 0, 0), "leher": (.12 * a, 0, 0), "kepala": (.34 * a, 0, 0), "bahuR": (-.18 * a, 0, .1 * a), "sikuR": (-.25 * a, 0, 0)}


GERAK = lambda: [klip(p, "diam", 6, 12, diam), klip(p, "serang", 5.0, 16, serang), klip(p, "raung", 4.0, 12, raung)]
if __name__ == "__main__":
    if "intip" in sys.argv:
        intip(p, .0036, os.path.join(AKAR, "trailer", "intip", p.nama), [((.85, -2.5, .72), (0, 0, .47)), ((.16, -.70, .86), (.0, -.05, .835))], (760, 760))
    else:
        panggang(p, 12000, .0031, 2048, .0010, .018, perbesar(.755, 2.6), GERAK())
