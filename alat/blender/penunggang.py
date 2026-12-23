"""Penunggang naga: remaja nelayan; rompi biru bersulam emas, samping songket, keris, ikat kepala, selendang panjang.
`-- muda` membuat Wulan muda, penunggang Kala Fajar, di atas kerangka yang sama (hanya untuk film).
Titik nol di pelana. Satuan 2,2 m; `D(samping, atas, depan)` memakai meter naga."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from manusia import *

S = 2.2
MUDA = "muda" in sys.argv
D = lambda x, y, z: np.array((x, -z, y), float) / S
p = Pahat("penunggang")
p.ao = .30
K, U = D(0, .965, .050), .150
for n, i, q in [("akar", None, D(0, 0, 0)), ("pinggang", "akar", D(0, .08, -.04)), ("dada", "pinggang", D(0, .40, -.01)), ("leher", "dada", D(0, .84, .02)), ("kepala", "leher", D(0, .96, .04)), ("rahang", "kepala", D(0, 1.02, .08)), ("ujung", "kepala", D(0, 1.21, -.13))]:
    p.sendi(n, i, q)
for n, s in (("L", 1), ("R", -1)):
    for t, i, q in (("bahu", "dada", (.205, .765, .005)), ("siku", "bahu", (.365, .37, .03)), ("tangan", "siku", (.160, .43, .33)), ("paha", "akar", (.13, .02, -.02)), ("lutut", "paha", (.52, -.02, .47)), ("kaki", "lutut", (.70, -.58, .22))):
        p.sendi(t + n, i + n if t not in ("bahu", "paha") else i, D(q[0] * s, q[1], q[2]))
for i in range(6):
    p.sendi(f"sel{i}", f"sel{i - 1}" if i else "dada", D(0, .90 - .02 * i, -.12 - .42 * i))
W = Wajah(p, K, U, kulit="#b07a52", bibir="#a3453d", alis="#140d0b", iris="#4a2a12", anak=.12, perempuan=1, senyum=.35) if MUDA else Wajah(p, K, U, kulit="#a06a45", bibir="#95503f", alis="#120c0a", iris="#4a2a12", anak=.40, senyum=.30)
NILA, NILA2, EMAS, MERAH, GADING, SOGA = (rgb(x) for x in ("#1c3a72", "#10224a", "#e2ac40", "#a81f1a", "#eadfc6", "#4a2c18"))
SELENDANG, SULAM = MERAH, EMAS
if MUDA:
    NILA, NILA2, SOGA, GADING = rgb("#8a2150"), rgb("#4e0f2e"), rgb("#4a1a2a"), rgb("#d9b06a")
    SELENDANG, SULAM = rgb("#ecd3a0"), rgb("#9a2338")


def emas(c, m):
    return lebur(c, EMAS, np.clip(m, 0, 1))


def bukaan(P):
    """Jarak ke tepi rompi yang terbuka di depan; negatif di dalam bukaan."""
    z = P[:, 2] * S
    w = (.045 + .085 * tangga(.45, .86, z)) / S
    return np.where(P[:, 1] < 0, np.abs(P[:, 0]) - w, .05)


def pahat_atasan(P, L):
    e = bukaan(P)
    return .0042 * tangga(-.001, .0015, e) + .0014 * np.exp(-((e - .008) / .0045) ** 2) + lipit(P, .55, 22) + tenun(P) * .8


def warna_atasan(P, L, N, ao, h):
    e, z = bukaan(P), P[:, 2] * S
    kemeja = lebur(GADING * .82, GADING, awan(P * 20))
    r = lebur(NILA2, NILA, .35 + .65 * awan(P * 14))
    tepi = np.exp(-((e - .009) / .0052) ** 2) * (.55 + .45 * np.sin(P[:, 2] * 620))
    r = emas(r, 1.3 * tepi)
    r = emas(r, .9 * tangga(.018, .008, np.abs(z - .165)) * (.4 + .6 * (np.sin(np.arctan2(P[:, 0], P[:, 1]) * 40) > -.2)))
    # punggung: matahari bersulam yang terlihat dari belakang naga
    x, y = P[:, 0] * S, z - .56
    q, a = np.hypot(x, y), np.arctan2(y, x)
    g = lambda d, l: np.exp(-(d / l) ** 2)
    m = g(q - .040, .006) + tangga(.018, .013, q) + g(q - .098, .005) + tangga(.02, .0, np.abs(np.sin(a * 8)) * q * .9 - .010) * (q > .052) * (q < .092)
    r = emas(r, m * (P[:, 1] > 0))
    bintik = g(np.hypot((x * 14) % 1 - .5, (z * 14 + .5 * (np.floor(x * 14) % 2)) % 1 - .5), .10) * (q > .115)
    r = emas(r, .55 * bintik * (e > .02))
    c = lebur(kemeja, r, tangga(-.001, .001, e))
    return c * (.9 + .18 * derau(P * 260)[:, None]), np.zeros(len(P)), np.full(len(P), .82)


def warna_songket(P, L, N, ao, h):
    u, v = L[:, 3] * L[:, 4] / .030, L[:, 2] / .030
    f = lambda x: np.abs(x - np.round(x))
    c = lebur(rgb("#6d1216"), rgb("#a02420"), awan(P * 12))
    w = f(u) + f(v)
    c = emas(c, .95 * tangga(.07, .03, np.abs(w - .36)) + .9 * tangga(.13, .09, w) + .6 * tangga(.05, .02, np.abs(w - .62)))
    return c * (.9 + .2 * derau(P * 260)[:, None]), np.zeros(len(P)), np.full(len(P), .55)


def warna_celana(P, L, N, ao, h):
    c = lebur(SOGA * .8, SOGA * 1.35, awan(P * 16))
    c = lebur(c, rgb("#c99a5a"), .55 * parang(L[:, 3] * L[:, 4], L[:, 2], .034))
    return c * (.9 + .18 * derau(P * 260)[:, None]), np.zeros(len(P)), np.full(len(P), .9)


def warna_ikat(P, L, N, ao, h):
    c = lebur(MERAH * .8, MERAH * 1.2, awan(P * 24))
    return emas(c, .9 * tangga(.05, .02, np.abs(P[:, 2] - .5495 + .10 * P[:, 1]) * 8) * (P[:, 1] < .06)) * (.9 + .2 * derau(P * 260)[:, None]), np.zeros(len(P)), np.full(len(P), .8)


# selendang: sehelai kain yang memang bergelombang, bukan pipa pipih
Y0, Y1, Z0, Z1 = .10 / S, 2.46 / S, .90 / S, .80 / S


def _kain(P):
    v = np.clip((P[:, 1] - Y0) / (Y1 - Y0), 0, 1)
    w = (.105 + .105 * v ** .7 + .012 * np.sin(v * 21)) / S
    z = Z0 + (Z1 - Z0) * v + (.012 + .016 * v) / S * np.sin(P[:, 0] / w * 4.2 + v * 8) + .020 / S * np.sin(v * 19 + P[:, 0] / w)
    return v, w, z


def bentuk_kain(P):
    v, w, z = _kain(P)
    d = np.maximum(np.abs(P[:, 2] - z) * .82 - .0052, np.abs(P[:, 0]) - w)
    return np.maximum(d, np.maximum(Y0 - P[:, 1], P[:, 1] - Y1 + .012 * np.abs(np.sin(P[:, 0] * 260))))


def sulam(c, m):
    return lebur(c, SULAM, np.clip(m, 0, 1))


def warna_selendang(P, L, N, ao, h):
    v, w, _ = _kain(P)
    x = np.abs(P[:, 0]) / w
    c = lebur(SELENDANG * .85, SELENDANG * 1.15, awan(P * 9))
    c = sulam(c, tangga(.035, .015, np.abs(x - .80)) + .8 * tangga(.03, .012, np.abs(x - .93)))
    c = sulam(c, .85 * parang(P[:, 0], P[:, 1], .034) * tangga(.70, .76, v) * tangga(.80, .74, x))
    c = sulam(c, tangga(.012, .006, np.abs(v - .71)) + tangga(.975, .985, v))
    c = sulam(c, .7 * np.exp(-(np.hypot((P[:, 1] * 18) % 1 - .5, P[:, 0] * 18) / .11) ** 2) * (v < .69))
    return c * (.9 + .2 * derau(P * 240)[:, None]), np.zeros(len(P)), np.full(len(P), .72)


bahan = lambda f, w: (f, w)
polos = lambda c1, c2, k, f=30: (lambda P, L, N, ao, h: (lebur(rgb(c1), rgb(c2), awan(P * f)) * (.88 + .2 * derau(P * 200)[:, None]), np.zeros(len(P)), np.full(len(P), k)))
p.bahan.update(atasan=(pahat_atasan, warna_atasan), songket=(lambda P, L: lipit(P, .8, 22) + tenun(P), warna_songket), celana=(lambda P, L: lipit(P, 1.0, 24) + tenun(P), warna_celana), ikat=(lambda P, L: lipit(P, .6, 34) + tenun(P), warna_ikat),
               selendang=(lambda P, L: tenun(P), warna_selendang), kulitlembu=(lambda P, L: .0012 * (awan(P * 60) - .5), polos("#2a1710", "#5a3622", .55)), emas=(None, polos("#c98f2c", "#f0c768", .24)),
               kayu=(lambda P, L: .0006 * (gurat(P * np.array((90, 90, 30), F), 2) - .5), polos("#1d100a", "#4a2a16", .35)),
               bara=(None, lambda P, L, N, ao, h: (np.tile(rgb("#ff9a35"), (len(P), 1)), np.full(len(P), .9), np.full(len(P), .3))),
               rambut=rambut(p, W, "#0d0907", "#33251d", lambda Q: np.stack([Q[:, 0] * 1.1, Q[:, 1] * 1.2, np.full(len(Q), -.6)], 1), .40, .022))
# badan
Rk = lambda T: [(y / S, rx / S, ry / S, 0, -c / S) for y, rx, ry, c in T]
rok(p, Rk([(-.05, .205, .165, -.045), (.10, .185, .145, -.035), (.28, .180, .138, -.012), (.48, .215, .155, .008), (.66, .238, .152, .012), (.78, .205, .122, .014), (.86, .115, .088, .020)]), ["pinggang", "pinggang", "pinggang", "dada", "dada", "dada"], "atasan", .02)
p.rantai([D(-.17, .775, .008), D(0, .80, .010), D(.17, .775, .008)], [.090 / S, .105 / S, .090 / S], "dada", "atasan", .022)
p.rantai([D(0, .80, .015), D(0, .99, .045)], [.078 / S, .070 / S], "leher", "kulit", .012)
p.rantai([D(-.05, .86, .085), D(-.028, .75, .155), D(0, .665, .178), D(.028, .75, .155), D(.05, .86, .085)], [.0036] * 5, "dada", "kulitlembu", .001)
p.elips(D(0, .635, .185), (.0135, .009, .017), "dada", "bara", .001)
p.cincin(D(0, .660, .182), .0065, .0028, "dada", "emas", .001, poros((0, 1, 0)))
# sabuk, samping songket, keris
p.cincin(D(0, .115, -.035), .160 / S, .034 / S, "pinggang", "songket", .004, np.diag((1.14, .92, 1.0)), pipih=.62)
p.kotak(D(0, .115, .125), np.array((.038, .014, .034)) / S, "pinggang", "emas", .001, bulat=.004)
rok(p, Rk([(-.13, .275, .235, .0), (-.02, .250, .205, -.02), (.10, .195, .155, -.035)]), ["akar", "pinggang"], "songket", .02, 8, .05)
p.rantai([D(.13, -.10, -.205), D(.02, .06, -.225), D(-.085, .20, -.215)], [.020 / S, .026 / S, .030 / S], "pinggang", "emas", .001)
p.elips(D(-.10, .222, -.213), np.array((.085, .022, .030)) / S, "pinggang", "kayu", .004, putar(y=.55))
p.rantai([D(-.105, .235, -.212), D(-.150, .295, -.222), D(-.158, .345, -.250)], [.018 / S, .026 / S, .022 / S], "pinggang", "kayu", .004)
for n, s in (("L", 1), ("R", -1)):
    J = {k: np.array(p.tulang[p.no[k + n]][2]) for k in ("bahu", "siku", "tangan", "paha", "lutut", "kaki")}
    m = lambda a, b, t: J[a] * (1 - t) + J[b] * t
    p.rantai([J["bahu"], m("bahu", "siku", .30)], [.092 / S, .098 / S], "bahu" + n, "atasan", .018)
    if MUDA:  # lengan kebaya sampai bawah siku
        p.rantai([J["bahu"], m("bahu", "siku", .5), J["siku"], m("siku", "tangan", .30)], [.080 / S, .078 / S, .068 / S, .080 / S], "bahu" + n, "atasan", .010)
    else:
        p.rantai([m("bahu", "siku", .22), m("bahu", "siku", .38)], [.074 / S, .092 / S], "bahu" + n, "atasan", .003, kurang=True)
    p.rantai([J["bahu"], m("bahu", "siku", .45), J["siku"]], [.070 / S, .070 / S, .054 / S], "bahu" + n, "kulit", .002)
    p.cincin(m("bahu", "siku", .56), .066 / S, .008 / S, "bahu" + n, "emas", .001, poros(J["siku"] - J["bahu"]), pipih=.6)
    p.elips(m("bahu", "siku", .56) + np.array((s * .066, 0, .004)) / S, np.array((.010, .022, .028)) / S, "bahu" + n, "emas", .003)
    p.rantai([J["siku"], m("siku", "tangan", .35), J["tangan"]], [.054 / S, .060 / S, .040 / S], "siku" + n, "kulit", .012)
    p.rantai([m("siku", "tangan", .42), m("siku", "tangan", .95)], [.064 / S, .050 / S], "siku" + n, "kulitlembu", .002)
    for t in (.45, .92):
        p.cincin(m("siku", "tangan", t), (.063 - .012 * (t > .5)) / S, .006 / S, "siku" + n, "emas", .001, poros(J["tangan"] - J["siku"]))
    tangan(p, "tangan" + n, J["tangan"], (-.10 * s, -1, .02), (.35 * s, 0, 1), s, .060, tekuk=(1.35, 1.4, 1.4, 1.4))
    # kaki mengangkang; samping songket menutup separuh paha
    p.rantai([J["paha"], m("paha", "lutut", .55), J["lutut"]], [.128 / S, .112 / S, .092 / S], "paha" + n, "celana", .015)
    p.rantai([J["paha"], m("paha", "lutut", .50)], [.150 / S, .142 / S], "paha" + n, "songket", .012)
    p.rantai([m("paha", "lutut", .46), m("paha", "lutut", .62)], [.120 / S, .140 / S], "paha" + n, "songket", .003, kurang=True)
    p.rantai([m("paha", "lutut", .40), J["lutut"]], [.114 / S, .092 / S], "paha" + n, "celana", .004)
    p.rantai([J["lutut"], m("lutut", "kaki", .35), m("lutut", "kaki", .80)], [.092 / S, .098 / S, .070 / S], "lutut" + n, "celana", .012)
    p.rantai([m("lutut", "kaki", .56), m("lutut", "kaki", 1.0)], [.088 / S, .060 / S], "lutut" + n, "kulitlembu", .003)
    p.cincin(m("lutut", "kaki", .57), .084 / S, .014 / S, "lutut" + n, "emas", .002, poros(J["kaki"] - J["lutut"]), pipih=.7)
    t = J["kaki"] * S
    q = lambda x, a, b: t + np.array((x * s, -b, a))
    p.rantai([q(0, -.02, -.02) / S, q(.004, -.075, .10) / S, q(.010, -.090, .23) / S, q(.004, -.070, .295) / S], [.062 / S, .060 / S, .054 / S, .030 / S], "kaki" + n, "kulitlembu", .010)
    p.elips(q(0, -.062, -.03) / S, np.array((.052, .062, .050)) / S, "kaki" + n, "kulitlembu", .012)
    p.kotak(q(.004, -.128, .11) / S, np.array((.050, .180, .012)) / S, "kaki" + n, "kayu", .004, bulat=.004)
# rambut dan ikat kepala
tudung(p, W.q(0, .09, .64), np.array((.405, .475, .415)) * U, W.q(0, -.50, .36), np.array((.320, .43, .33)) * U, "kepala", "rambut", .012 * U)
if MUDA:  # rambut disanggul, sisanya tergerai, bertusuk konde emas
    for i in range(9):
        a = (i - 4) / 4
        p.rantai([W.q(a * .33, -.30 + abs(a) * .16, .80 - abs(a) * .12), W.q(a * .40, .06, .92 - abs(a) * .16), W.q(a * .20, .46, .78)], [.060 * U, .085 * U, .075 * U], "kepala", "rambut", .035 * U)
    for s in (-1, 1):
        p.rantai([W.q(s * .37, -.16, .62), W.q(s * .42, -.10, .40), W.q(s * .40, -.06, .12), W.q(s * .36, -.03, -.06)], [.050 * U, .046 * U, .032 * U, .006 * U], "kepala", "rambut", .02 * U)
    p.elips(W.q(0, .55, .80), np.array((.235, .20, .225)) * U, "kepala", "rambut", .02 * U)
    p.cincin(W.q(0, .47, .79), .185 * U, .030 * U, "kepala", "emas", .002, poros((0, 1, .1)))
    for s in (-1, 0, 1):
        p.rantai([W.q(s * .10, .52, .95), W.q(s * .20, .50, 1.13 - .03 * abs(s))], [.014 * U, .022 * U], "kepala", "emas", .001)
        p.elips(W.q(s * .205, .50, 1.15 - .03 * abs(s)), .034 * U, "kepala", "emas", .002)
    for s, l in ((-.12, .9), (0, 1.15), (.12, 1.0)):
        p.rantai([W.q(s, .58, .68), W.q(s * 1.6, .95 * l, .55), W.q(s * 2.0, 1.45 * l, .42), W.q(s * 2.6, 2.05 * l, .40)], [.085 * U, .115 * U, .095 * U, .010 * U], "ujung", "rambut", .03 * U)
    for s in (-1, 1):
        p.elips(W.q(s * .372, .02, .33), .022 * U, "kepala", "emas", .001)
        p.elips(W.q(s * .374, .02, .27), np.array((.014, .014, .030)) * U, "kepala", "emas", .001)
else:
    for i, (a, b, l) in enumerate(((-.30, .72, .20), (-.20, .86, .25), (-.08, .93, .27), (.06, .95, .24), (.18, .88, .28), (.29, .74, .20))):
        p.rantai([W.q(a, -.345 + abs(a) * .45, .74), W.q(a * 1.12 + .02, -.415 + abs(a) * .50, .67), W.q(a * 1.22 + .05, -.405 + abs(a) * .55, .70 - l * .62)], [.048 * U, .046 * U, .006 * U], "kepala", "rambut", .016 * U)
        p.rantai([W.q(a * .8, -.10 + .05 * i, .90), W.q(a * .9 + .03, -.02 + .06 * i, 1.03), W.q(a + .07, .10 + .06 * i, 1.07 - .02 * i)], [.075 * U, .055 * U, .006 * U], "kepala", "rambut", .03 * U)
    for i in range(11):
        a = -1.9 + i * .38
        o = np.array((math.sin(a) * .40, math.cos(a) * .46 + .09, 0))
        p.rantai([W.q(o[0] * .95, o[1] * .95, .52), W.q(o[0] * 1.10, o[1] * 1.10, .34), W.q(o[0] * 1.12, o[1] * 1.16, .16 + .05 * (i % 2))], [.085 * U, .070 * U, .010 * U], "kepala", "rambut", .03 * U)
    p.cincin(W.q(0, .045, .735), .400 * U, .052 * U, "kepala", "ikat", .004, putar(.10) @ np.diag((.96, 1.12, 1)).astype(float), pipih=.55)
    p.elips(W.q(0, .53, .70), np.array((.095, .070, .085)) * U, "ujung", "ikat", .006)
    for s, l in ((-1, 1.0), (1, 1.25)):
        p.rantai([W.q(s * .03, .55, .70), W.q(s * .16, .85 * l, .70), W.q(s * .20, 1.30 * l, .58), W.q(s * .30, 1.85 * l, .56)], [.075 * U, .120 * U, .125 * U, .095 * U], "ujung", "ikat", .004, pipih=((0, 0, 1), 2.6) if s > 0 else ((.6, 0, .8), 2.6))
# selendang: melingkar di leher, menjuntai panjang ke belakang
p.cincin(D(0, .865, .018), .096 / S, .044 / S, "dada", "selendang", .008, putar(-.20), pipih=.85)
p.elips(D(0, .885, -.105), np.array((.085, .060, .055)) / S, "dada", "selendang", .012)
tb = lambda P: np.array([p.no[f"sel{i}"] for i in range(6)])[np.clip(((P[:, 1] * S - .12) / .42).astype(int), 0, 5)]
tb.semua = {p.no[f"sel{i}"] for i in range(6)}
tb.ruas = (np.array([D(0, .90 - .02 * i, -.12 - .42 * i) for i in range(6)] + [D(0, .80, -2.46)], F), np.full(7, .01, F), [p.no[f"sel{i}"] for i in range(6)])
p.fungsi(bentuk_kain, (-.115, Y0, Z1 - .035), (.115, Y1, Z0 + .035), tb, "selendang", .006)


def bobot(P, lembut, dasar=p.bobot):
    """Selendang melengkung rata: bobotnya berpindah sepanjang ruas, tidak patah di sendi."""
    T, B = dasar(P, lembut)
    kain = np.isin(T[:, 0], list(tb.semua))
    x = np.clip((P[kain, 1] * S - .12) / .42, 0, 4.999)
    i, f = x.astype(int), x - x.astype(int)
    a = np.array([p.no[f"sel{k}"] for k in range(6)])
    T[kain], B[kain] = 0, 0
    T[kain, 0], T[kain, 1] = a[i], a[np.minimum(i + 1, 5)]
    b = np.round(f * 255)
    B[kain, 0], B[kain, 1] = 255 - b, b
    return T, B


p.bobot = bobot


# ---------- gerak
def putaran(n, U1, F1, a):
    """Lengan `n` dari sikap memegang tali menuju arah lengan atas U1 dan lengan bawah F1, sejauh `a`."""
    b, s, t = (Vector(p.tulang[p.no[x + n]][2]) for x in ("bahu", "siku", "tangan"))
    q1 = (s - b).normalized().rotation_difference(Vector(U1).normalized())
    q2 = (t - s).normalized().rotation_difference(q1.inverted() @ Vector(F1).normalized())
    r = lambda q: Quaternion(q.axis, q.angle * a)
    return {"bahu" + n: r(q1), "siku" + n: r(q2)}


def diam(t):
    w = math.tau * t
    n, g = math.sin(2 * w), math.sin(w + .6)
    return {"dada": (.020 * n, .015 * g, .02 * g), "leher": (-.010 * n, 0, 0), "kepala": (-.02 + .012 * math.sin(2 * w - .8), .015 * g, .05 * math.sin(w)), "bahuL": (.030 * math.sin(2 * w - .5), 0, .02 * g), "bahuR": (.030 * math.sin(2 * w - .9), 0, .02 * g),
            "sikuL": (-.03 * math.sin(2 * w - .5), 0, 0), "sikuR": (-.03 * math.sin(2 * w - .9), 0, 0), "ujung": (.10 * math.sin(3 * w), .05 * math.sin(2 * w), .16 * math.sin(3 * w - 1)), "lututL": (.02 * n, 0, 0), "lututR": (.02 * n, 0, 0)}


def serang(t):
    """Menunjuk ke depan: aba-aba menyembur. Sikap penuh pada 0,3 sampai 0,7."""
    a = kunci(t, [(0, 0), (.3, 1), (.7, 1), (1, 0)])
    return {**putaran("R", (-.30, -.92, .10), (.12, -.98, .14), a), "dada": (.07 * a, 0, .20 * a), "kepala": (-.05 * a, 0, -.16 * a), "rahang": (.30 * a, 0, 0), "bahuL": (.10 * a, 0, 0)}


def raung(t):
    """Mengepalkan tangan ke langit. Sikap penuh pada 0,3 sampai 0,7."""
    a = kunci(t, [(0, 0), (.3, 1), (.7, 1), (1, 0)])
    return {**putaran("R", (-.42, -.25, .86), (.10, -.12, .98), a), "dada": (-.10 * a, .06 * a, .06 * a), "kepala": (-.20 * a, 0, -.06 * a), "rahang": (.42 * a, 0, 0), "bahuL": (.12 * a, 0, 0)}


GERAK = lambda: [klip(p, "diam", 5, 12, diam), klip(p, "serang", 2.0, 20, serang), klip(p, "raung", 2.0, 20, raung)]
if __name__ == "__main__":
    if "intip" in sys.argv:
        intip(p, .0040, os.path.join(AKAR, "trailer", "intip", p.nama + "_muda" * MUDA), [((1.5, -2.6, .95), (.0, .05, .14)), ((-1.3, 2.4, 1.1), (0, .25, .14)), ((.18, -.95, .56), (0, -.02, .50))], (760, 760))
    else:
        panggang(p, 13000, .0033, 2048, .0011, .018, perbesar(.42, 1.7), GERAK(), "penunggang_muda" if MUDA else None)
