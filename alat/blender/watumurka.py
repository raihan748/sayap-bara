"""Watu Murka: dwarapala, arca penjaga candi dari batu andesit yang bangun dari tidurnya."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pahat import *

p = Pahat("watumurka")
p.ao = 1.0
LUMUT, BATU1, BATU2, CAHYA = rgb("#56662f"), rgb("#74757a"), rgb("#4b4c52"), rgb("#7ff5e6")

for n, i, q in [("akar", None, (0, 0, -.38)), ("perut", "akar", (0, 0, -.12)), ("dada", "perut", (0, .02, .28)), ("leher", "dada", (0, -.02, .62)), ("kepala", "leher", (0, -.04, .74)),
                ("rahang", "kepala", (0, -.02, .78)), ("bahuL", "dada", (.5, .02, .46)), ("sikuL", "bahuL", (.84, .02, .1)), ("tanganL", "sikuL", (.9, -.36, -.12)),
                ("bahuR", "dada", (-.5, .02, .46)), ("sikuR", "bahuR", (-.86, 0, .12)), ("tanganR", "sikuR", (-.92, -.4, .02)), ("gada", "tanganR", (-.93, -.48, .03)),
                ("pahaL", "akar", (.24, 0, -.44)), ("lututL", "pahaL", (.5, -.2, -.72)), ("kakiL", "lututL", (.47, -.02, -1.04)),
                ("pahaR", "akar", (-.24, 0, -.44)), ("lututR", "pahaR", (-.5, -.2, -.72)), ("kakiR", "lututR", (-.47, -.02, -1.04))]:
    p.sendi(n, i, q)

# ---------- bahan
def ukir(P, L):
    """Pori andesit, gompal, retakan, dan sambungan balok candi."""
    a, b = sel(P * 3.1 + 3)
    r = 1 - tangga(.0, .05, (b - a) + .05 * (awan(P * 14) - .5))
    r = r * tangga(.5, .6, awan(P * 1.7 + 5) - .08 * (P[:, 2] > .66))
    baris = np.floor(P[:, 2] / .21)
    s = np.minimum(np.abs(P[:, 2] / .21 - np.round(P[:, 2] / .21)) * .21, np.abs((P[:, 0] + baris * .13) / .33 - np.round((P[:, 0] + baris * .13) / .33)) * .33)
    s = 1 - tangga(.0, .007, s + .003 * (awan(P * 20) - .5))
    pori = tangga(.66, .82, derau(P * 74)) * .7 + tangga(.74, .86, derau(P * 38 + 9))
    q = P * 4.6 + 2  # gompal: bidang patah yang rata, bukan benjolan
    c1, _ = sel(q, .8)
    gompal = tangga(.60, .66, awan(P * 3.1 + 7, 2)) * np.clip(.7 - c1, 0, 1)
    pahat = np.abs(np.sin((P[:, 2] * .8 + P[:, 0] * .5 + .1 * awan(P * 5)) * 150))  # bekas pahat
    return .003 * (awan(P * 12) - .5) + .004 * (awan(P * 44, 2) - .5) - .0028 * pori - .020 * r - .009 * s - .026 * gompal + .0012 * pahat


def warna_batu(P, L, N, ao, h):
    a, b = sel(P * 3.1 + 3)
    retak = (1 - tangga(.0, .020, (b - a) + .05 * (awan(P * 14) - .5))) * tangga(.53, .62, awan(P * 1.7 + 5) - .08 * (P[:, 2] > .66))
    c = lebur(BATU2, BATU1, tangga(.3, .7, awan(P * 6)))
    c = lebur(c, rgb("#96979b"), .55 * tangga(.55, .8, awan(P * 22 + 4)))
    c = lebur(c, rgb("#26272b"), .6 * tangga(.0, -.02, h) * .9)
    luntur = tangga(.5, .75, awan(P * np.array([7, 7, 1.3], F) + 8)) * (1 - np.abs(N[:, 2]))
    c = lebur(c, rgb("#2f3034"), .55 * luntur)
    lumut = tangga(.35, .75, N[:, 2] + 1.1 * (awan(P * 5 + 1) - .5)) * tangga(.42, .6, awan(P * 8 + 3)) + .5 * tangga(.55, .3, ao) * tangga(.5, .7, awan(P * 6))
    c = lebur(c, lebur(rgb("#3d481d"), LUMUT, awan(P * 45, 2)), np.clip(lumut, 0, .9))
    c = lebur(c, CAHYA, retak)
    return c, retak * .95, .9 - .15 * retak


def halus_batu(P, L):
    return ukir(P, L) * .45


def rambut(P, L):
    a, b = sel(P * 9.5, .3)
    return .040 * np.sqrt(np.clip(1 - (a * 1.75) ** 2, 0, 1)) - .016 + .0035 * np.sin(a * 30) + .3 * ukir(P, L)


def warna_mata(P, L, N, ao, h):
    r = np.sqrt(L[:, 0] ** 2 + L[:, 2] ** 2) / .07
    c = lebur(rgb("#041512"), CAHYA, tangga(.2, .27, r))
    c = lebur(c, rgb("#1d8f8a"), tangga(.6, .95, r) * .7)
    return c, np.clip(.95 * tangga(.2, .27, r), 0, 1), np.full(len(P), .3)


def ukiran(P, L):
    """Sulur timbul pada perhiasan."""
    q = P * 17
    u = np.sin(q[:, 0] + 1.6 * np.sin(q[:, 2] * .9)) * np.sin(q[:, 2] + 1.6 * np.sin(q[:, 0] * .8 + q[:, 1]))
    return .011 * tangga(.0, .5, np.abs(u)) + .5 * ukir(P, L)


def gelang(P, L):
    """Pita berukir: deret belah ketupat di antara dua baris manik."""
    u = np.arctan2(L[:, 1], L[:, 0]) * np.hypot(L[:, 0], L[:, 1]) / .074
    v = L[:, 2] / .030
    f = lambda x: np.abs(x - np.round(x))
    ketupat = np.clip(1 - f(u) * 2.4 - np.abs(v) * .95, 0, 1)
    manik = np.clip(1 - (f(u * 3) * 2.2) ** 2 - ((np.abs(v) - 1.15) * 2.4) ** 2, 0, 1) ** .5
    return .017 * tangga(.05, .3, ketupat) - .008 * tangga(.55, .75, ketupat) + .012 * manik - .008 + .35 * ukir(P, L)


def tumpal(P, L):
    """Kelopak dan sulur pada lempeng hias."""
    r, a = np.hypot(L[:, 0], L[:, 2]), np.arctan2(L[:, 0], L[:, 2])
    k = np.abs(np.sin(a * 4)) * .5 + .5
    ring = np.sin(r / .012 - 2.2 * k)
    return .008 * tangga(-.2, .5, ring) - .003 + .35 * ukir(P, L)


def warna_ukiran(P, L, N, ao, h):
    c, e, k = warna_batu(P, L, N, ao, h)
    return lebur(c, rgb("#b08d52"), .55 * tangga(.0, .008, h)), e * .4, k


def warna_gigi(P, L, N, ao, h):
    return lebur(rgb('#8d8068'), rgb('#d9cdb0'), tangga(.3, .7, awan(P * 16)) * ao), np.zeros(len(P)), np.full(len(P), .55)


p.bahan = dict(gigi=(None, warna_gigi), batu=(ukir, warna_batu), wajah=(halus_batu, warna_batu), rambut=(rambut, warna_batu), mata=(None, warna_mata), hias=(ukiran, warna_ukiran), gelang=(gelang, warna_ukiran), tumpal=(tumpal, warna_ukiran),
               gelap=(None, lambda P, L, N, ao, h: (np.tile(rgb("#0b1a18"), (len(P), 1)), np.full(len(P), .10), np.full(len(P), .9))))

# ---------- badan
p.elips((0, .02, -.36), (.36, .29, .22), "akar", "batu", 0)
p.elips((0, -.08, -.08), (.42, .39, .34), "perut", "batu", .12)
p.elips((0, .02, .3), (.47, .32, .3), "dada", "batu", .16)
for s in (-1, 1):
    p.elips((s * .2, -.2, .37), (.21, .13, .15), "dada", "batu", .07)
    p.elips((s * .33, .12, .44), (.24, .2, .2), "dada", "batu", .12)
p.elips((0, -.455, -.12), (.03, .03, .03), "perut", "batu", .03, kurang=True)
p.rantai([(0, .03, .5), (0, -.03, .74)], [.24, .2], ["leher"], "batu", .1)
for n, s in (("L", 1), ("R", -1)):
    e, t = p.tulang[p.no["siku" + n]][2], p.tulang[p.no["tangan" + n]][2]
    b = (s * .5, .02, .46)
    p.rantai([b, tuple(np.array(b) * .45 + np.array(e) * .55), e], [.185, .185, .13], "bahu" + n, "batu", .09)
    p.elips((s * .58, .02, .49), (.2, .2, .18), "bahu" + n, "batu", .1)
    p.rantai([e, tuple(np.array(e) * .6 + np.array(t) * .4), t], [.135, .155, .1], "siku" + n, "batu", .05)
    # kelat bahu dan gelang
    m = tuple(np.array(b) * .5 + np.array(e) * .5)
    p.cincin(m, .175, .034, "bahu" + n, "gelang", .015, poros(np.array(e) - b), pipih=.6)
    p.elips((m[0] + s * .1, m[1] - .14, m[2] + .03), (.075, .05, .1), "bahu" + n, "tumpal", .02)
    w = tuple(np.array(e) * .22 + np.array(t) * .78)
    p.cincin(w, .115, .036, "siku" + n, "gelang", .015, poros(np.array(t) - e), pipih=.7)
    # tangan: telapak dan jari menggenggam
    a = satuan(np.array(t) - e)
    T = np.array(t) + a * .07
    R = poros(a, (0, 0, 1))
    p.elips(T, (.105, .085, .11), "tangan" + n, "batu", .05, R)
    for i in range(4):
        q = T + np.array([0, 0, .075 - .05 * i])
        ke = np.array([-s * .02, -.1, 0])
        p.rantai([q + a * .04, q + a * .11 + (s * .03, 0, 0), q + a * .12 + (-s * .06, -.01, 0), q + a * .05 + (-s * .1, 0, 0)], [.036, .038, .034, .028], "tangan" + n, "batu", .012)
    p.rantai([T + (0, 0, .07), T + a * .06 + (-s * .06, 0, .11), T + a * .1 + (-s * .1, 0, .07)], [.04, .038, .03], "tangan" + n, "batu", .02)
    # kaki
    h, l, k = (p.tulang[p.no[x + n]][2] for x in ("paha", "lutut", "kaki"))
    p.rantai([h, l], [.215, .165], "paha" + n, "batu", .1)
    p.elips(np.array(l) + (0, -.05, .01), (.12, .09, .12), "lutut" + n, "batu", .05)
    p.rantai([l, tuple(np.array(l) * .5 + np.array(k) * .5 + (0, .04, 0)), k], [.155, .16, .115], "lutut" + n, "batu", .06)
    p.cincin(np.array(k) + (0, 0, .05), .13, .034, "lutut" + n, "gelang", .015, pipih=.7)
    p.elips(np.array(k) + (s * .02, -.12, -.05), (.13, .23, .085), "kaki" + n, "batu", .05)
    for i in range(5):
        p.elips(np.array(k) + (s * (-.085 + .045 * i), -.31 + .012 * abs(i - 1), -.075), (.031 - .002 * i, .05, .036), "kaki" + n, "batu", .014)

# ---------- kepala dwarapala
K = np.array([0, -.06, .92])
p.elips(K + (0, .03, .03), (.285, .27, .27), "kepala", "wajah", .06)
p.elips(K + (0, -.09, -.12), (.24, .2, .15), "kepala", "wajah", .1)
for s in (-1, 1):
    p.elips(K + (s * .15, -.16, -.06), (.1, .1, .09), "kepala", "wajah", .06)
    p.rantai([K + (s * .02, -.275, .062), K + (s * .1, -.305, .118), K + (s * .19, -.25, .168), K + (s * .275, -.12, .15)], [.036, .052, .046, .02], "kepala", "wajah", .03)
    p.elips(K + (s * .105, -.235, .055), (.092, .06, .082), "kepala", "wajah", .03, kurang=True)
    p.elips(K + (s * .105, -.215, .055), (.07, .07, .07), "kepala", "mata", .0)
    p.cincin(K + (s * .105, -.238, .055), .082, .017, "kepala", "wajah", .012, poros((s * .15, -1, 0)))
    p.rantai([K + (s * .035, -.27, .075), K + (s * .105, -.3, .098), K + (s * .18, -.25, .1)], [.018, .026, .016], "kepala", "wajah", .01)
    # telinga panjang dan sumping
    p.elips(K + (s * .29, .02, .02), (.045, .09, .12), "kepala", "wajah", .03)
    p.rantai([K + (s * .295, .0, -.06), K + (s * .31, -.01, -.2)], [.035, .045], "kepala", "wajah", .02)
    p.cincin(K + (s * .315, -.01, -.22), .05, .022, "kepala", "gelang", .01, poros((1, 0, 0)))
    p.elips(K + (s * .3, -.02, .14), (.05, .08, .11), "kepala", "tumpal", .02)
    p.elips(K + (s * .062, -.31, -.045), (.052, .05, .042), "kepala", "wajah", .025)
p.rantai([K + (0, -.25, .1), K + (0, -.325, -.03)], [.036, .06], "kepala", "wajah", .04)
p.elips(K + (0, -.27, -.17), (.19, .16, .068), "kepala", "gelap", .015, kurang=True)
p.rantai([K + (-.2, -.2, -.11), K + (-.1, -.3, -.095), K + (0, -.32, -.1), K + (.1, -.3, -.095), K + (.2, -.2, -.11)], [.026, .034, .03, .034, .026], "kepala", "wajah", .02)
# kumis melengkung
for s in (-1, 1):
    p.rantai([K + (s * .02, -.335, -.075), K + (s * .12, -.325, -.085), K + (s * .2, -.25, -.06), K + (s * .245, -.2, .0)], [.018, .026, .02, .008], "kepala", "hias", .012)
    for x, l in ((.045, .035), (.09, .04)):
        p.rantai([K + (s * x, -.285, -.115), K + (s * x, -.288, -.115 - l)], [.022, .014], "kepala", "gigi", .004)
    p.rantai([K + (s * .145, -.27, -.11), K + (s * .155, -.315, -.235)], [.034, .005], "kepala", "gigi", .006)
# rahang bawah dan taring yang mencuat ke atas
p.elips(K + (0, -.13, -.25), (.2, .18, .075), "rahang", "wajah", .04)
p.rantai([K + (-.16, -.2, -.2), K + (-.08, -.285, -.215), K + (.08, -.285, -.215), K + (.16, -.2, -.2)], [.03, .036, .036, .03], "rahang", "wajah", .025)
for s in (-1, 1):
    p.rantai([K + (s * .105, -.275, -.21), K + (s * .118, -.315, -.085)], [.034, .004], "rahang", "gigi", .006)
    for x in (.03, .075):
        p.rantai([K + (s * x, -.275, -.2), K + (s * x, -.28, -.16)], [.02, .013], "rahang", "gigi", .004)
p.elips(K + (0, -.24, -.29), (.08, .06, .06), "rahang", "rambut", .03)
# rambut ikal, ikat kepala, sanggul
p.elips(K + (0, .07, .1), (.315, .29, .265), "kepala", "rambut", .015)
p.elips(K + (0, .2, -.1), (.27, .2, .22), "kepala", "rambut", .03)
p.elips(K + (0, .1, .36), (.15, .15, .13), "kepala", "rambut", .02)
p.cincin(K + (0, .035, .2), .272, .036, "kepala", "gelang", .012, putar(.22), pipih=.62)
p.elips(K + (0, -.25, .29), (.07, .04, .1), "kepala", "tumpal", .02)
p.cincin(K + (0, .1, .28), .14, .026, "kepala", "gelang", .01)
# kalung besar, selempang ular, ikat pinggang, kain
p.cincin((0, -.03, .52), .29, .05, "dada", "gelang", .02, putar(.42), pipih=.55)
p.elips((0, -.33, .36), (.1, .045, .11), "dada", "tumpal", .02)
p.rantai([(.36, .05, .58), (.3, -.24, .4), (.08, -.4, .1), (-.2, -.42, -.12), (-.4, -.2, -.2), (-.42, .05, -.16)], .043, ["dada", "dada", "perut", "perut", "perut"], "hias", .012)
p.cincin((0, .0, -.31), .36, .07, "akar", "gelang", .02, pipih=.75)
p.elips((0, -.37, -.31), (.12, .055, .12), "akar", "tumpal", .02)
p.kotak((0, -.3, -.62), (.12, .035, .27), "akar", "hias", .03, putar(-.12), .025)
p.kotak((0, .27, -.6), (.2, .035, .24), "akar", "hias", .03, putar(.12), .025)
# gada
g0 = np.array(p.tulang[p.no["gada"]][2])
p.rantai([g0 + (.02, -.03, -.3), g0 + (.0, 0, .3)], [.05, .045], "gada", "batu", .0)
p.elips(g0 + (.02, -.03, -.34), (.085, .085, .075), "gada", "tumpal", .015)
p.rantai([g0 + (0, 0, .3), g0 + (0, 0, .42), g0 + (-.01, .01, .86), g0 + (-.01, .01, 1.0)], [.08, .15, .2, .11], "gada", "batu", .02)
for z, r in ((.33, .12), (.55, .19), (.78, .215)):
    p.cincin(g0 + (0, 0, z), r - .015, .03, "gada", "gelang", .012, pipih=.7)


# ---------- gerak
def diam(t):
    w = math.tau * t
    n, g = math.sin(w), math.sin(w + 1.1)
    return {"geser": (0, 0, .008 * n), "perut": (.02 * n, .0, .02 * g), "dada": (-.035 * n, 0, .03 * g), "leher": (.03 * g, 0, -.04 * g), "kepala": (.03 * n, .03 * g, .10 * math.sin(w * 1 + 2.4)),
            "rahang": (.05 + .05 * g, 0, 0), "bahuL": (.04 * g, .05 * n, 0), "sikuL": (.06 * n, 0, 0), "bahuR": (-.05 * g, -.04 * n, 0), "sikuR": (.05 * g, 0, 0), "tanganR": (.06 * n, 0, 0),
            "pahaL": (.015 * n, 0, 0), "pahaR": (.015 * n, 0, 0), "lututL": (-.02 * n, 0, 0), "lututR": (-.02 * n, 0, 0)}


def serang(t):
    # ancang-ancang ke belakang, hantam, getar, kembali
    a = kunci(t, [(0, 0), (.36, 1), (.42, 1.05), (.56, -.62), (.62, -.53), (.68, -.6), (.8, -.55), (1, 0)])
    b = kunci(t, [(0, 0), (.36, -.5), (.44, -.55), (.55, 1), (.8, .9), (1, 0)])
    r = kunci(t, [(0, 0), (.3, .6), (.5, 1), (.8, .4), (1, 0)])
    return {"geser": (0, -.10 * max(b, 0), -.09 * max(b, 0)), "akar": (.12 * b, 0, -.16 * a), "perut": (.20 * b, 0, -.18 * a), "dada": (.28 * b, .10 * a, -.28 * a), "leher": (-.18 * b, 0, .16 * a), "kepala": (-.2 * b, 0, .2 * a),
            "rahang": (.55 * r, 0, 0), "bahuR": (-2.0 * max(a, 0) + .55 * max(-a, 0), .55 * a, .35 * a), "sikuR": (-.75 * max(a, 0) + .35 * max(-a, 0), 0, 0), "tanganR": (-.5 * max(a, 0) + 1.35 * max(-a, 0), 0, 0),
            "bahuL": (.45 * b, .35 * abs(b), 0), "sikuL": (-.4 * r, 0, 0), "pahaL": (-.16 * b, 0, 0), "pahaR": (.10 * b, 0, 0), "lututL": (.12 * b, 0, 0), "lututR": (-.1 * b, 0, 0)}


def raung(t):
    a = kunci(t, [(0, 0), (.2, -.35), (.36, 1), (.78, 1), (1, 0)])
    g = a * math.sin(t * 95) * .018
    return {"perut": (-.12 * a, 0, g), "dada": (-.26 * a, 0, g), "leher": (-.16 * a, 0, 0), "kepala": (-.34 * a + g, g, 0), "rahang": (.85 * max(a, 0) + g * 2, 0, 0),
            "bahuL": (.35 * a, -.75 * a, -.2 * a), "sikuL": (-.7 * a, 0, .2 * a), "bahuR": (.35 * a, .75 * a, .2 * a), "sikuR": (-.6 * a, 0, -.2 * a), "tanganR": (.3 * a, 0, 0), "geser": (0, .03 * a, .02 * a)}


GERAK = lambda: [klip(p, "diam", 5, 12, diam), klip(p, "serang", 2.4, 30, serang), klip(p, "raung", 2.8, 20, raung)]
if __name__ == "__main__":
    if "intip" in sys.argv:
        intip(p, .0125, os.path.join(AKAR, "trailer", "intip", p.nama), [((1.4, -4.6, .3), (-.1, -.05, .1)), ((.5, -2.0, 1.0), (0, 0, .9))], (760, 760))
    else:
        panggang(p, 19000, .0095, 2048, .0028, .05, perbesar(.62, 1.8), GERAK())
