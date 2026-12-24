"""Penunggang Topeng dan naganya: topeng kayu gading berjamang emas, kain batik, naga arang ungu yang sisiknya retak membara.
`topeng.py` memakai pahatan yang sama dengan warna dan ukuran lain untuk Pasukan Topeng.
Satuan naga 6 m (skala di misi kejar); penunggang dipahat tersendiri seperti `penunggang.py`, satuannya 2,2 m."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from satwa import *

PASUKAN = globals().get("PASUKAN", False)
R3 = (lambda a, b: a if not PASUKAN else b)
SISIK1, SISIK2 = rgb(R3("#1d1526", "#0f2230")), rgb(R3("#4d3163", "#2f6f80"))
PERUT1, PERUT2 = rgb(R3("#33202c", "#3a3330")), rgb(R3("#7f5d69", "#b59a72"))
SELAPUT1, SELAPUT2 = rgb(R3("#1d0e30", "#0d2c33")), rgb(R3("#53257a", "#1f7a78"))
BARA = rgb(R3("#ff6a3a", "#ff4a2a"))
EMAS = rgb("#cf9431")
GADING = rgb("#e9dcc0")

# ================= naga =================
n = Satwa("naga")
TB = [(0, -1.30, .44), (0, -1.16, .425), (0, -.98, .36), (0, -.78, .255), (0, -.56, .145), (0, -.30, .06), (0, 0, .02), (0, .30, .02), (0, .62, .03), (0, .95, .03), (0, 1.28, .02), (0, 1.60, .04), (0, 1.90, .09), (0, 2.08, .14)]
RB = [.082, .088, .100, .128, .172, .205, .195, .158, .112, .080, .056, .038, .022, .012]
for a, b, q in [("akar", None, (0, 0, .02)), ("dada", "akar", (0, -.15, .04)), ("leher1", "dada", (0, -.60, .165)), ("leher2", "leher1", (0, -.85, .29)), ("leher3", "leher2", (0, -1.08, .40)), ("kepala", "leher3", (0, -1.25, .44)), ("rahang", "kepala", (0, -1.33, .395)),
                ("ekor1", "akar", (0, .40, .02)), ("ekor2", "ekor1", (0, .72, .03)), ("ekor3", "ekor2", (0, 1.02, .03)), ("ekor4", "ekor3", (0, 1.32, .02)), ("ekor5", "ekor4", (0, 1.62, .04)), ("ekor6", "ekor5", (0, 1.90, .09))]:
    n.sendi(a, b, q)
S0, E0, W0 = (.13, -.26, .17), (.56, -.02, .25), (.98, -.40, .30)
JARI = [(1.80, -.16, .24), (1.62, .36, .22), (1.22, .66, .20), (.76, .70, .17)]
for h, s in (("L", 1), ("R", -1)):
    m = lambda q: (q[0] * s, q[1], q[2])
    n.sendi("sayap" + h, "dada", m(S0))
    n.sendi("lengan" + h, "sayap" + h, m(E0))
    n.sendi("jari" + h, "lengan" + h, m(W0))
    n.sendi("ujung" + h, "jari" + h, m((1.40, -.28, .27)))
    n.sendi("kdepan" + h, "dada", m((.14, -.42, .03)))
    n.sendi("cdepan" + h, "kdepan" + h, m((.25, -.27, -.17)))
    n.sendi("kblkg" + h, "akar", m((.12, .24, .0)))
    n.sendi("cblkg" + h, "kblkg" + h, m((.24, .12, -.17)))


def corak_badan(P, L, N, c, e):
    r = retak(P, 4.6, .05) * tangga(-.5, .2, N[:, 2] + .4)
    e = np.maximum(e, r * .85)
    c = lebur(c, BARA, r)
    # garis punggung lebih gelap, sisik emas berselang di pinggirnya
    c = lebur(c, SISIK1 * .6, .7 * tangga(.05, .0, np.abs(P[:, 0])) * (N[:, 2] > 0))
    return c, e


perut = lambda P, N, L: tangga(-.42, -.62, N[:, 2])


def pelat(P, L):
    b = perut(P, None if P is None else n_arah(P), L)
    g = np.abs(np.sin(L[:, 2] / .055 * math.pi)) ** .35
    return (1 - b) * .0100 * (sisik(L, 26, .046)[0] - .4) + b * .0055 * (g - .6)


def n_arah(P):
    """Arah kasar badan dari sumbunya; cukup untuk memilih perut."""
    y = P[:, 1]
    T = np.array(TB)
    c = np.stack([np.zeros(len(P)), np.interp(y, T[:, 1], T[:, 2])], 1)
    v = np.stack([P[:, 0], np.zeros(len(P)), P[:, 2] - c[:, 1]], 1)
    return satuan(v)


def warna_badan(P, L, N, ao, h):
    t, tepi, a = sisik(L, 26, .046)
    c = lebur(SISIK1, SISIK2, np.clip(.10 + .65 * (t - .3) + .40 * a + .4 * (awan(P * 4) - .5), 0, 1)) * (.30 + .75 * tepi[:, None] ** .8)
    b = perut(P, n_arah(P), L)
    g = np.abs(np.sin(L[:, 2] / .055 * math.pi)) ** .35
    c = lebur(c, lebur(PERUT1, PERUT2, g * (.55 + .6 * awan(P * 9))), b)
    c, e = corak_badan(P, L, N, c, np.zeros(len(P), F))
    return c * (.35 + .65 * ao[:, None]), e, np.full(len(P), .46, F) + .2 * (1 - tepi)


def warna_kepala(P, L, N, ao, h):
    t, e0 = kerikil(P, 30)
    c = lebur(SISIK1, SISIK2 * 1.05, np.clip(.15 + .5 * awan(P * 7) + .35 * t, 0, 1)) * (.5 + .5 * t[:, None])
    c = lebur(c, lebur(PERUT1, PERUT2, .7), tangga(-.25, -.6, N[:, 2]))
    r = retak(P, 6.5, .05, 5.0) * (P[:, 1] > -1.52)
    return lebur(c, BARA, r) * (.35 + .65 * ao[:, None]), r * .85, np.full(len(P), .44)


def warna_selaput(P, L, N, ao, h):
    u, v, d = np.abs(L[:, 0]), L[:, 1], -L[:, 3]
    pusat = np.hypot(u - W0[0], v - W0[1])
    c = lebur(SELAPUT1, SELAPUT2, np.clip(.15 + .75 * awan(P * np.array((3, 3, 3), F)) + .25 * (N[:, 2] < 0) - .25 * tangga(.5, .1, pusat), 0, 1))
    urat = tangga(.70, .86, gurat(np.stack([u * 7, v * 7, u * 0], 1), 2))
    c = lebur(c, SELAPUT1 * .55, urat * .7)
    # pita batik parang emas menyusuri tepi belakang
    belakang = tangga(-.30, -.12, v + .25 * tangga(.9, 1.8, u) * 0) * (u > .2)
    pita = tangga(.135, .128, d) * tangga(.012, .018, d) * belakang
    motif = parang(u, v, .062)
    c = lebur(c, lebur(rgb("#1a0c22"), rgb("#e9b85a"), motif), pita * .95)
    garis = (puncak(d - .135, .006) + puncak(d - .014, .008)) * belakang
    c = lebur(c, EMAS, np.clip(garis, 0, 1))
    # sebaran kawung samar di tengah selaput
    k = kawung(u, v, .115) * tangga(.17, .24, d) * tangga(.16, .30, u)
    c = lebur(c, SELAPUT2 * 1.5, .30 * k)
    e = .22 * pita * motif * (.5 + .5 * awan(P * 6))
    return c * (.45 + .55 * ao[:, None]), e, np.full(len(P), .62)


lipat = lambda P, L: .0035 * (gurat(np.stack([L[:, 0] * 6, L[:, 1] * 6, L[:, 0] * 0], 1), 2) - .5)
n.bahan.update(badan=(pelat, warna_badan), kepala=(lambda P, L: .0045 * (kerikil(P, 30)[0] - .5), warna_kepala), selaput=(lipat, warna_selaput),
               kaki=(lambda P, L: .004 * (kerikil(P, 26)[0] - .5), warna_kepala), tulangsayap=kulit_sisik(12, .035, SISIK1 * .8, SISIK2 * .8, .003),
               tanduk=bahan_tulang(R3("#1a1014", "#15120e"), R3("#a87432", "#a8926a"), 26, .46, .0010), taring=bahan_tulang("#b89a6a", "#f6ecd2", 0, .3, 0), emas=bahan_emas(ukir=.004, f=46),
               mata=bahan_mata(R3("#ff9a2a", "#ffd23a"), "#7a1408", .9), lidah=bahan_polos("#4a1020", "#a83048", .4), dalam=bahan_polos("#1a060a", "#4a1218", .6),
               kulitlembu=bahan_polos("#1c100b", "#4a2c1a", .5, 30, .0015), sungut=bahan_polos(R3("#3a2046", "#143a44"), R3("#c07a3a", "#c9b48a"), .5, 8))


def warna_lapik(P, L, N, ao, h):
    v = P[:, 1]
    a = np.arctan2(P[:, 0], P[:, 2] - .06) * .24
    c = lebur(rgb("#2a0f14"), rgb("#8f1f22"), .3 + .6 * awan(P * 10))
    c = lebur(c, GADING * .95, .85 * kawung(a, v, .062))
    tepi = np.minimum(np.abs(v + .60), np.abs(v + .20))
    c = lebur(c, EMAS, tangga(.020, .014, tepi) + tangga(.018, .010, np.abs(P[:, 2] - .085)))
    return c * (.5 + .5 * ao[:, None]), np.zeros(len(P)), np.full(len(P), .75)


def warna_bilah(P, L, N, ao, h):
    d = -L[:, 3]
    c = lebur(SISIK1 * .8, SISIK2, awan(P * 9))
    r = retak(P, 9, .07, 3.0) * tangga(.018, .030, d)
    c = lebur(lebur(c, EMAS, tangga(.016, .011, d)), BARA, r)
    return c * (.5 + .5 * ao[:, None]), r * .85, np.full(len(P), .42)


n.bahan["bilah"] = (None, warna_bilah)
n.bahan["lapik"] = (lambda P, L: tenun(P, 120), warna_lapik)

n.kini = "badan"
n.rantai(TB, RB, ["kepala", "leher3", "leher2", "leher1", "dada", "dada", "akar", "akar", "ekor1", "ekor2", "ekor3", "ekor4", "ekor5"], "badan", .05)
n.elips((0, -.42, .02), (.165, .22, .150), "dada", "badan", .08)
# bilah ekor
bilah = garis_lengkung([(0, -.10), (.055, .02), (.15, .10), (.085, .15), (.10, .24), (.03, .28), (0, .46), (-.03, .28), (-.10, .24), (-.085, .15), (-.15, .10), (-.055, .02)], 4)
n.lembar(bilah, "ekor6", "bilah", O=(0, 1.98, .115), U=(1, 0, 0), V=(0, .96, .28), tebal=.011, k=.02)
# sirip punggung: lidah api kecil, kosong di bawah pelana
for i in range(24):
    y = -1.16 + i * .125
    if -.66 < y < -.12:
        continue
    T = np.array(TB)
    z, r = np.interp(y, T[:, 1], T[:, 2]), np.interp(y, T[:, 1], RB)
    t = .095 * (1 - .55 * abs(y - .1) / 1.8) + .02
    tl = "leher3" if y < -1.05 else "leher2" if y < -.8 else "leher1" if y < -.6 else "akar" if y < .4 else f"ekor{min(6, 1 + int((y - .4) / .3))}"
    n.duri((0, y, z + r * .86), (0, y + .10, z + r + t), .030, tl, "tanduk", (0, -.018, .012), .012, 3, pipih=((1, 0, 0), 1.9))
# kaki
for h, s in (("L", 1), ("R", -1)):
    m = lambda x, y, z: (x * s, y, z)
    n.rantai([m(.12, -.42, .04), m(.19, -.34, -.08), m(.245, -.27, -.17)], [.088, .070, .050], "kdepan" + h, "kaki", .05)
    n.rantai([m(.245, -.27, -.17), m(.225, -.38, -.235), m(.205, -.47, -.27)], [.050, .036, .032], "cdepan" + h, "kaki", .03)
    n.rantai([m(.10, .22, .02), m(.18, .17, -.08), m(.24, .11, -.17)], [.112, .092, .058], "kblkg" + h, "kaki", .06)
    n.rantai([m(.24, .11, -.17), m(.225, .27, -.215), m(.205, .42, -.235), m(.20, .50, -.25)], [.056, .038, .030, .034], "cblkg" + h, "kaki", .03)
    for j, d in enumerate((-.055, 0, .055)):
        a, b = np.array(m(.205 + d * .5, -.49, -.275)), np.array(m(.205 + d * 1.3, -.555 + abs(d) * .4, -.300))
        n.rantai([a, b], [.024, .017], "cdepan" + h, "kaki", .012)
        n.duri(b, b + np.array((d * .3 * s, -.055, -.040)), .014, "cdepan" + h, "tanduk", (0, -.008, .010), .004, 3)
        a, b = np.array(m(.20 + d * .5, .52, -.255)), np.array(m(.20 + d * 1.3, .595 - abs(d) * .4, -.275))
        n.rantai([a, b], [.026, .018], "cblkg" + h, "kaki", .012)
        n.duri(b, b + np.array((d * .3 * s, .060, -.030)), .015, "cblkg" + h, "tanduk", (0, .008, .012), .004, 3)

# ---- kepala
n.kini = "kepala"
n.elips((0, -1.335, .455), (.098, .135, .082), "kepala", "kepala", .05)
n.rantai([(0, -1.36, .462), (0, -1.50, .448), (0, -1.625, .432)], [.078, .060, .046], "kepala", "kepala", .05, pipih=((0, 0, 1), 1.18))
n.elips((0, -1.655, .436), (.044, .040, .034), "kepala", "kepala", .03)
n.rantai([(0, -1.30, .385), (0, -1.46, .345), (0, -1.60, .318)], [.056, .040, .027], "rahang", "kepala", .012, pipih=((0, 0, 1), 1.35))
n.elips((0, -1.45, .392), (.040, .135, .022), "kepala", "dalam", .012, kurang=True, R=putar(x=.17))
n.rantai([(0, -1.36, .382), (0, -1.48, .366), (0, -1.575, .356)], [.022, .021, .010], "rahang", "lidah", .004, pipih=((0, 0, 1), 2.0))
for s in (-1, 1):
    n.rantai([(s * .040, -1.54, .488), (s * .070, -1.435, .520), (s * .088, -1.335, .520), (s * .094, -1.27, .500)], [.010, .023, .026, .012], "kepala", "kepala", .022)
    n.elips((s * .070, -1.418, .480), (.032, .036, .030), "kepala", "kepala", .012, kurang=True)
    n.elips((s * .064, -1.415, .479), (.0285, .0285, .0285), "kepala", "mata", .001, R=poros((s * .86, -.46, .14)))
    n.elips((s * .026, -1.672, .456), (.018, .020, .014), "kepala", "kepala", .012)
    n.elips((s * .030, -1.690, .458), (.008, .012, .007), "kepala", "dalam", .004, kurang=True)
    n.elips((s * .082, -1.30, .400), (.034, .062, .050), "kepala", "kepala", .03)
    # tanduk besar melengkung, tanduk kecil, duri pipi
    n.rantai([(s * .058, -1.285, .510), (s * .100, -1.20, .590), (s * .128, -1.06, .640), (s * .132, -.92, .655), (s * .105, -.80, .700)], [.034, .031, .024, .015, .002], "kepala", "tanduk", .012)
    n.duri((s * .090, -1.275, .470), (s * .185, -1.09, .500), .022, "kepala", "tanduk", (0, .01, -.022), .010)
    n.duri((s * .088, -1.255, .405), (s * .165, -1.10, .365), .018, "kepala", "tanduk", (.01 * s, 0, -.014), .010)
    n.duri((s * .046, -1.33, .345), (s * .085, -1.20, .285), .014, "rahang", "tanduk", (0, 0, -.012), .008)
    # sungut panjang naga Nusantara
    n.rantai([(s * (.040 + .185 * math.sin(t * 1.5)), -1.655 - .035 * math.sin(t * 6) * (t < .5) + .70 * t ** 1.5, .418 - .075 * math.sin(t * 3.6) + .030 * math.sin(t * 9)) for t in np.linspace(0, 1, 13)], list(np.linspace(.0088, .0022, 13)), "kepala", "sungut", .004)
    for i in range(7):
        y = -1.655 + i * .042
        p1 = tangga(-1.66, -1.36, np.array([y]))[0]
        x = .030 + .032 * p1
        l = (.046, .030, .040, .028, .034, .026, .022)[i]
        n.duri((s * x, y, .408 + .004 * i), (s * (x + .003), y - .006, .408 + .004 * i - l), .0095, "kepala", "taring", (0, -.004, 0), .002, 3)
        if i < 6:
            n.duri((s * x * .82, y + .035, .336 + .009 * i), (s * x * .86, y + .030, .336 + .009 * i + l * .85), .0085, "rahang", "taring", (0, -.003, 0), .002, 3)
# jamang emas di dahi dan kalung bermata bara
daun = garis_lengkung([(-.075, 0), (-.060, .055), (-.034, .035), (-.022, .085), (0, .150), (.022, .085), (.034, .035), (.060, .055), (.075, 0), (0, -.022)], 4)
n.lembar(daun, "kepala", "emas", O=(0, -1.405, .530), U=(1, 0, 0), V=(0, .62, .78), W=(0, -.78, .62), tinggi=lambda u, v: -2.6 * u * u, tebal=.0075, k=.006)
n.elips((0, -1.385, .562), (.014, .010, .018), "kepala", "bara", .002)
n.bahan["bara"] = (None, lambda P, L, N, ao, h: (np.tile(BARA * 1.1, (len(P), 1)), np.full(len(P), .95), np.full(len(P), .15)))
A = satuan(np.array((0, -.225, .125)))
KA, KT, KU = np.array((0, -.715, .222), F), np.array((0, -.8821, .4711), F), np.array((0, .4711, .8821), F)


def uv_kalung(P):
    q = P - KA
    return np.arctan2(q[:, 0], q @ KU) * .1528, q @ KT


def warna_kalung(P, L, N, ao, h):
    """Kalung emas berukir: deretan ketupat bermata merah di antara dua untai manik."""
    u, v = uv_kalung(P)
    w, e, k = emas_kalung[1](P, L, N, ao, h)
    k1 = np.abs(u / .040 - np.round(u / .040)) * 2 + np.abs(v) / .021
    w = lebur(w * (.55 + .45 * tangga(.10, .0, np.abs(k1 - .78)))[:, None], rgb("#7a1014"), tangga(.42, .34, k1))
    return w, e + .0 * k1, k


def ukir_kalung(P, L):
    u, v = uv_kalung(P)
    k1 = np.abs(u / .040 - np.round(u / .040)) * 2 + np.abs(v) / .021
    manik = np.maximum(0, 1 - ((u / .016 - np.round(u / .016)) * 2) ** 2) * puncak(np.abs(v) - .024, .006)
    return .0065 * tangga(.95, .70, k1) - .0035 * puncak(k1 - .55, .10) + .0050 * manik


emas_kalung = bahan_emas()
n.bahan["kalung"] = (ukir_kalung, warna_kalung)
n.cincin((0, -.715, .222), .150, .030, "leher1", "kalung", .006, poros((0, -.88, .47)), pipih=.62)
n.cincin((0, -.690, .208), .158, .011, "leher1", "emas", .004, poros((0, -.88, .47)))
n.elips((0, -.790, .098), (.028, .016, .034), "leher1", "emas", .008)
n.elips((0, -.804, .096), (.015, .010, .019), "leher1", "bara", .002)
# lapik batik, pelana kulit, gagang ukir
n.kini = "badan"


def bentuk_lapik(P):
    A, r = np.array(TB[3:8], F), np.array(RB[3:8], F)
    y = P[:, 1]
    c, q = np.interp(y, A[:, 1], A[:, 2]), np.interp(y, A[:, 1], r)
    d = np.abs(np.hypot(P[:, 0], P[:, 2] - c) - q - .012) - .010
    return np.maximum(np.maximum(d, np.maximum(-.60 - y, y + .20)), .085 - P[:, 2])


n.fungsi(bentuk_lapik, (-.24, -.61, .07), (.24, -.19, .36), "dada", "lapik", .004)
n.elips((0, -.40, .285), (.105, .150, .030), "dada", "kulitlembu", .012)
n.rantai([(-.085, -.28, .300), (0, -.262, .342), (.085, -.28, .300)], [.018, .026, .018], "dada", "kulitlembu", .015)
n.rantai([(0, -.545, .278), (0, -.575, .335), (0, -.560, .372)], [.022, .015, .020], "dada", "emas", .008)

# ---- sayap
n.kini = "sayap"
zs = lambda x: np.interp(np.abs(x), [.10, .30, .56, .98, 1.40, 1.80], [.115, .195, .250, .300, .270, .235])


def tinggi_selaput(u, v):
    """Selaput menggembung di antara jari-jarinya."""
    x = np.abs(u)
    dx, dy = x - W0[0], v - W0[1]
    r, a = np.hypot(dx, dy), np.arctan2(dy, dx)
    s = [math.atan2(j[1] - W0[1], j[0] - W0[0]) for j in JARI] + [math.atan2(.42 - W0[1], .13 - W0[0])]
    i = np.clip(np.searchsorted(s, a) - 1, 0, 3)
    s = np.array(s)
    t = np.clip((a - s[i]) / (s[i + 1] - s[i]), 0, 1)
    return zs(u) + .055 * np.sin(math.pi * t) ** 1.0 * tangga(.05, .75, r) * (a > s[0]) + .010 * np.sin(r * 26) * np.sin(math.pi * t)


pus = W0[:2]
tepi = [(.10, -.30), (.22, -.335), (.42, -.375), (.70, -.43), (.98, -.425)] + lekuk((1.02, -.42), JARI[0][:2], -.02, 5) + lekuk(JARI[0][:2], JARI[1][:2], .12, 7, pus) + lekuk(JARI[1][:2], JARI[2][:2], .12, 7, pus) + lekuk(JARI[2][:2], JARI[3][:2], .11, 7, pus) + lekuk(JARI[3][:2], (.10, .46), .13, 7, (.4, -.2)) + [(.10, .46), (.05, .2)]
SIMPUL = lambda h: [(.10, "dada"), (.24, "sayap" + h), (.46, "sayap" + h), (.66, "lengan" + h), (.88, "lengan" + h), (1.06, "jari" + h), (1.30, "jari" + h), (1.52, "ujung" + h)]
for h, s in (("L", 1), ("R", -1)):
    kx = lambda P, s=s: P[:, 0] * s
    m = lambda q: (q[0] * s, q[1], q[2])
    n.lembar(tepi, "sayap" + h, "selaput", U=(s, 0, 0), V=(0, 1, 0), W=(0, 0, 1), tinggi=tinggi_selaput, tebal=.0085, k=.012)
    n.jalur(kx, SIMPUL(h))
    n.rantai([m((.09, -.24, .13)), m(S0), m((.33, -.12, .215)), m(E0)], [.085, .078, .056, .042], "sayap" + h, "tulangsayap", .035)
    n.jalur(kx, SIMPUL(h))
    n.rantai([m(E0), m((.76, -.22, .285)), m(W0)], [.042, .032, .034], "lengan" + h, "tulangsayap", .02)
    n.jalur(kx, SIMPUL(h))
    n.duri(m((.99, -.41, .31)), m((1.06, -.60, .345)), .022, "jari" + h, "tanduk", (.02 * s, 0, .012), .008)
    n.jalur(kx, SIMPUL(h))
    for j, q in enumerate(JARI):
        T = [np.array(W0) + (np.array(q) - np.array(W0)) * t for t in (0, .25, .5, .75, 1.02)]
        d = satuan(np.array((q[1] - W0[1], W0[0] - q[0], 0)))
        T = [np.array((t[0], t[1], 0)) + d * (-.045 if j == 0 else -.03) * math.sin(i / 4 * math.pi) for i, t in enumerate(T)]
        T = [m((t[0], t[1], float(zs(t[0])) + .003)) for t in T]
        n.rantai(T, [.026, .020, .016, .012, .003], "jari" + h, "tulangsayap", .010)
        n.jalur(kx, SIMPUL(h))

# ================= penunggang =================
S = 2.2
D = lambda x, y, z: np.array((x, -z, y), float) / S
p = Satwa("orang")
p.ao = .30
K, U = D(0, .955, .115), .150
for a, b, q in [("pelana", None, D(0, 0, 0)), ("pinggang", "pelana", D(0, .08, -.04)), ("dadaO", "pinggang", D(0, .40, .02)), ("leherO", "dadaO", D(0, .83, .075)), ("kepalaO", "leherO", D(0, .95, .10)), ("ijuk1", "kepalaO", D(0, 1.20, -.06)), ("ijuk2", "ijuk1", D(0, 1.05, -.42))]:
    p.sendi(a, b, q)
for h, s in (("L", 1), ("R", -1)):
    for t, i, q in (("bahu", "dadaO", (.205, .755, .055)), ("siku", "bahu", (.370, .40, .10)), ("tangan", "siku", (.110, .30, .42)), ("paha", "pelana", (.13, .02, -.02)), ("lutut", "paha", (.50, -.02, .44)), ("kaki", "lutut", (.66, -.56, .20))):
        p.sendi(t + h, i + h if t not in ("bahu", "paha") else i, D(q[0] * s, q[1], q[2]))
for i in range(5):
    p.sendi(f"sel{i}", f"sel{i - 1}" if i else "dadaO", D(0, .80 - .05 * i, -.12 - .46 * i))
Q_ = lambda x, y, z: K + np.array((x, y, z)) * U
KAIN1, KAIN2 = rgb(R3("#241309", "#10202a")), rgb(R3("#e0bd8a", "#d8c9a0"))
BAJU, BAJU2 = rgb(R3("#15101a", "#141a20")), rgb(R3("#5c3a72", "#8a2a20"))
KIBAR, KIBAR2 = rgb(R3("#4a080e", "#123a44")), rgb(R3("#720a0d", "#2f8a86"))


def kain_goyang(P):
    return .9 + .18 * derau(P * 260)[:, None]


def tepi_baju(P):
    z = P[:, 2] * S
    return np.abs(P[:, 0] - .10 * (z - .45) / S * 0) - (.020 + .05 * tangga(.5, .85, z)) / S


def warna_atasan(P, L, N, ao, h):
    z = P[:, 2] * S
    c = lebur(BAJU * .8, BAJU * 1.3, awan(P * 14))
    a = np.arctan2(P[:, 0], P[:, 1]) * .10
    c = lebur(c, BAJU2, .75 * parang(a, P[:, 2], .040))
    e = tepi_baju(P)
    depan = P[:, 1] < 0
    pinggir = (puncak(e, .0045) + puncak(e - .014, .0025)) * depan
    pinggir = pinggir + puncak(z - .155, .012) + puncak(z - .20, .006)
    # sulur emas di dada dan punggung
    ax = np.abs(P[:, 0]) - (.030 + .030 * tangga(.30, .75, z))
    pita = (np.abs(ax) < .017) * (z > .24)
    ketupat = np.abs(P[:, 2] / .022 - np.round(P[:, 2] / .022)) + np.abs(ax) / .026
    pinggir = np.maximum(pinggir, pita * np.clip(tangga(.62, .56, ketupat) - tangga(.34, .28, ketupat) + tangga(.16, .10, ketupat), 0, 1))
    pinggir = np.maximum(pinggir, (puncak(np.abs(ax) - .0185, .0022)) * (z > .24))
    c = lebur(c, EMAS, np.clip(pinggir, 0, 1))
    return c * kain_goyang(P) * (.4 + .6 * ao[:, None]), np.zeros(len(P)), np.full(len(P), .72)


def warna_batik(P, L, N, ao, h):
    u, v = L[:, 3] * L[:, 4], L[:, 2]
    c = lebur(KAIN1, KAIN1 * 1.8 + .02, awan(P * 12))
    c = lebur(c, KAIN2, .92 * kawung(u, v, .036))
    return c * kain_goyang(P) * (.4 + .6 * ao[:, None]), np.zeros(len(P)), np.full(len(P), .85)


def warna_celana(P, L, N, ao, h):
    c = lebur(BAJU * .9, BAJU * 1.9, awan(P * 16))
    return c * kain_goyang(P) * (.4 + .6 * ao[:, None]), np.zeros(len(P)), np.full(len(P), .9)


def warna_songket(P, L, N, ao, h):
    u, v = L[:, 3] * L[:, 4] / .030, L[:, 2] / .030
    f = lambda x: np.abs(x - np.round(x))
    c, w = lebur(KIBAR, KIBAR2, awan(P * 12)), f(u) + f(v)
    c = lebur(c, EMAS, np.clip(.95 * tangga(.07, .03, np.abs(w - .36)) + .9 * tangga(.13, .09, w), 0, 1))
    return c * kain_goyang(P), np.zeros(len(P)), np.full(len(P), .55)


# topeng: gading tua, alis dan sinom hitam, bibir merah, retak membara di pipi kiri
RETAK = np.array([(.13, .86), (.165, .74), (.125, .66), (.175, .52), (.215, .44), (.17, .33), (.205, .22), (.16, .12)])


def garis2(x, z, T):
    d = np.full(len(x), 9.0)
    for a, b in zip(T, T[1:]):
        e, q = b - a, np.stack([x - a[0], z - a[1]], 1)
        t = np.clip(q @ e / (e @ e), 0, 1)
        d = np.minimum(d, np.hypot(*(q - t[:, None] * e).T))
    return d


def sabit(ax, z):
    """Celah mata bulan sabit: 1 di dalam celah. Nilai kedua: garis hitam di sekelilingnya."""
    t = np.clip((ax - .055) / .200, 0, 1)
    tengah = .500 + .030 * np.sin(t * math.pi) + .034 * t
    lebar = .0165 * np.sin(np.clip(t, .02, .98) * math.pi) ** .6
    dalam = np.abs(z - tengah) - lebar
    luar = (ax < .055) | (ax > .255)
    return tangga(.004, -.004, dalam) * ~luar, tangga(.020, .010, dalam) * (ax > .040) * (ax < .285)


def rinci_topeng(P, L):
    Q = (P - K) / U
    x, z = Q[:, 0], Q[:, 2]
    r = garis2(x + .012 * (derau(Q * 22) - .5), z, RETAK)
    h = .010 * (gurat(Q * np.array((16, 16, 5), F), 2) - .5) - .030 * tangga(.016, .004, r)
    pinggir = np.abs(np.hypot(x / .372, (z - .46) / .55) - .90)
    h = h + .014 * puncak(pinggir, .035) * (Q[:, 1] < -.05) - .030 * sabit(np.abs(x), z)[0]
    return h * U


def warna_topeng(P, L, N, ao, h):
    Q = (P - K) / U
    x, z, ax = Q[:, 0], Q[:, 2], np.abs(Q[:, 0])
    A1, A2, HITAM, MERAH = rgb(R3("#d6bd88", "#7a1410")), rgb(R3("#fbeecb", "#d8382a")), rgb("#130c0c"), rgb(R3("#a01c1c", "#f0dcae"))
    c = lebur(A1, A2, np.clip(.25 + .8 * awan(Q * 4), 0, 1))
    c = lebur(c, A1 * .62, .6 * tangga(.60, .80, gurat(Q * np.array((13, 13, 4), F), 2)))
    # alis tipis melengkung tinggi, garis mata, sinom di pelipis
    alis = np.abs(z - (.660 + .050 * np.sin(np.clip((ax - .03) / .25, 0, 1) * 2.7) - .03 * (ax > .2) * (ax - .2) * 6)) / (.020 - .012 * tangga(.05, .27, ax))
    c = lebur(c, HITAM, tangga(1.2, .7, alis) * (ax > .035) * (ax < .275))
    celah, garis = sabit(ax, z)
    c = lebur(c, HITAM, garis)
    c = lebur(c, HITAM, puncak(z - (.86 - .9 * (ax - .10) ** 2 - .02 * np.cos(ax * 60)), .012) * (ax < .27))
    # titik emas dan garis merah menyusuri tepi
    q = np.hypot(ax / .372, (z - .46) / .55)
    s = np.arctan2(ax, z - .46) * 14
    c = lebur(c, MERAH, puncak(q - .845, .020) * .9)
    c = lebur(c, EMAS, tangga(.42, .30, np.hypot((s - np.round(s)), (q - .905) * 16)))
    pipi = np.exp(-((ax - .19) ** 2 + (z - .33) ** 2) / .0075)
    c = lebur(c, MERAH, .32 * pipi)
    bulatan = np.hypot(ax - .195, z - .325)
    c = lebur(c, EMAS, puncak(bulatan - .040, .006) * .8 + tangga(.014, .008, bulatan))
    # titik di dahi (urna) dan bibir
    c = lebur(c, EMAS, tangga(.030, .022, np.hypot(x, z - .745)))
    c = lebur(c, MERAH, tangga(.020, .010, np.hypot(x, z - .745)))
    bibir = tangga(1.1, .9, np.hypot(ax / (.098), (z - .196 - .10 * ax) / .040)) * (Q[:, 1] < -.2)
    c = lebur(c, MERAH * .9, bibir)
    c = lebur(c, HITAM, puncak(z - (.196 + .55 * ax * ax * 4), .0075) * (ax < .105))
    r = garis2(x + .012 * (derau(Q * 22) - .5), z, RETAK)
    e = tangga(.012, .003, r) * (R3(1, 0))
    c = lebur(lebur(c, HITAM, tangga(.022, .010, r) * R3(1, .0)), BARA, e)
    c = lebur(c, BARA, celah)
    return c * (.55 + .45 * ao[:, None]), np.maximum(e, celah) * .9, np.full(len(P), .34)


lubang = (None, lambda P, L, N, ao, h: (np.tile(BARA * .9, (len(P), 1)) * tangga(.0, .5, ao)[:, None] * 0 + BARA, np.full(len(P), .85), np.full(len(P), .5)))
p.bahan.update(atasan=(lambda P, L: lipit(P, .55, 22) + tenun(P) * .8, warna_atasan), batik=(lambda P, L: lipit(P, .9, 20) + tenun(P), warna_batik), celana=(lambda P, L: lipit(P, 1.0, 24) + tenun(P), warna_celana),
               songket=(lambda P, L: lipit(P, .5, 22) + tenun(P), warna_songket), topeng=(rinci_topeng, warna_topeng), lubang=lubang, emas=bahan_emas(ukir=.0022, f=110), kulitlembu=bahan_polos("#120b09", "#3c261a", .45, 40, .0012),
               kayu=bahan_polos("#1d100a", "#5a3318", .35, 60, .0008), tudung=bahan_polos(R3("#0c090f", "#0c1216"), R3("#2c2236", "#24323a"), .9, 24, .002), ijuk=helai("#070506", R3("#2c1c2c", "#16242a"), U, 26, .030, .5), bara=n.bahan["bara"])

p.kini = "badan"
Rk = lambda T: [(y / S, rx / S, ry / S, 0, -c / S) for y, rx, ry, c in T]
rok(p, Rk([(-.05, .215, .175, -.045), (.10, .195, .150, -.035), (.28, .195, .145, .00), (.48, .232, .165, .035), (.66, .256, .162, .055), (.78, .215, .130, .062), (.86, .120, .092, .070)]), ["pinggang", "pinggang", "pinggang", "dadaO", "dadaO", "dadaO"], "atasan", .02)
p.rantai([D(-.18, .765, .058), D(0, .79, .060), D(.18, .765, .058)], [.098 / S, .110 / S, .098 / S], "dadaO", "atasan", .022)
p.rantai([D(0, .79, .065), D(0, .97, .095)], [.080 / S, .074 / S], "leherO", "tudung", .012)
# tali kulit menyilang, sabuk songket, kain batik, keris di punggung
p.rantai([D(-.185, .72, .185), D(-.05, .50, .225), D(.10, .28, .170), D(.185, .15, .03)], [.016 / S] * 4, "dadaO", "kulitlembu", .003, pipih=((0, 1, 0), 1.6))
p.elips(D(-.05, .50, .235), np.array((.034, .014, .034)) / S, "dadaO", "emas", .002)
p.elips(D(-.05, .50, .250), np.array((.015, .008, .015)) / S, "dadaO", "bara", .001)
p.cincin(D(0, .115, -.030), .172 / S, .040 / S, "pinggang", "songket", .004, np.diag((1.14, .92, 1.0)), pipih=.62)
p.kotak(D(0, .115, .140), np.array((.046, .016, .040)) / S, "pinggang", "emas", .001, bulat=.004)
rok(p, Rk([(-.16, .300, .270, .02), (-.02, .265, .220, -.01), (.10, .205, .165, -.033)]), ["pelana", "pinggang"], "batik", .02, 9, .06)
p.rantai([D(.14, -.08, -.215), D(.02, .08, -.235), D(-.09, .22, -.225)], [.020 / S, .028 / S, .032 / S], "pinggang", "emas", .001)
p.elips(D(-.105, .240, -.222), np.array((.090, .024, .032)) / S, "pinggang", "kayu", .004, putar(y=.55))
p.rantai([D(-.110, .255, -.222), D(-.160, .320, -.235), D(-.168, .375, -.265)], [.019 / S, .028 / S, .024 / S], "pinggang", "kayu", .004)
for h, s in (("L", 1), ("R", -1)):
    J = {k: np.array(p.tulang[p.no[k + h]][2]) for k in ("bahu", "siku", "tangan", "paha", "lutut", "kaki")}
    m = lambda a, b, t: J[a] * (1 - t) + J[b] * t
    p.rantai([J["bahu"], m("bahu", "siku", .5), J["siku"], m("siku", "tangan", .45)], [.094 / S, .084 / S, .070 / S, .076 / S], "bahu" + h, "atasan", .016)
    p.rantai([J["siku"], m("siku", "tangan", .5), J["tangan"]], [.060 / S, .058 / S, .042 / S], "siku" + h, "celana", .008)
    # bahu berlapis emas berbentuk daun, kelat, pelindung lengan
    for j, (r, y) in enumerate(((.118, .0), (.108, .055), (.096, .105))):
        p.elips(J["bahu"] + np.array((s * (.022 + .018 * j), 0, .030 - y)) / S, np.array((r, r * 1.02, .034)) / S, "bahu" + h, "emas" if j != 1 else "kulitlembu", .003, putar(y=s * (.55 + .16 * j)))
    p.cincin(m("bahu", "siku", .74), .080 / S, .012 / S, "bahu" + h, "emas", .002, poros(J["siku"] - J["bahu"]), pipih=.55)
    p.rantai([m("siku", "tangan", .40), m("siku", "tangan", .96)], [.070 / S, .054 / S], "siku" + h, "kulitlembu", .003)
    for t in (.42, .68, .94):
        p.cincin(m("siku", "tangan", t), (.070 - .030 * (t - .42)) / S, .007 / S, "siku" + h, "emas", .001, poros(J["tangan"] - J["siku"]))
    tangan(p, "tangan" + h, J["tangan"], (-.25 * s, -1, -.10), (.30 * s, -.1, 1), s, .062, "kulitlembu", tekuk=(1.35, 1.4, 1.4, 1.4))
    # paha berkain batik, celana, sepatu tinggi berpelindung emas
    p.rantai([J["paha"], m("paha", "lutut", .55), J["lutut"]], [.130 / S, .116 / S, .094 / S], "paha" + h, "celana", .015)
    p.rantai([J["paha"], m("paha", "lutut", .45), m("paha", "lutut", .74)], [.158 / S, .150 / S, .132 / S], "paha" + h, "batik", .014)
    p.rantai([m("paha", "lutut", .66), m("paha", "lutut", .86)], [.110 / S, .130 / S], "paha" + h, "batik", .003, kurang=True)
    p.rantai([m("paha", "lutut", .55), J["lutut"]], [.106 / S, .094 / S], "paha" + h, "celana", .004)
    p.elips(J["lutut"] + np.array((s * .02, -.050, .024)) / S, np.array((.074, .052, .080)) / S, "lutut" + h, "emas", .004)
    p.rantai([J["lutut"], m("lutut", "kaki", .35), m("lutut", "kaki", .85)], [.090 / S, .096 / S, .066 / S], "lutut" + h, "celana", .012)
    p.rantai([m("lutut", "kaki", .30), m("lutut", "kaki", .60), J["kaki"]], [.104 / S, .092 / S, .068 / S], "lutut" + h, "kulitlembu", .003)
    p.cincin(m("lutut", "kaki", .31), .102 / S, .013 / S, "lutut" + h, "emas", .002, poros(J["kaki"] - J["lutut"]), pipih=.7)
    t = J["kaki"] * S
    q = lambda x, a, b: t + np.array((x * s, -b, a))
    p.rantai([q(0, -.02, -.02) / S, q(.004, -.075, .10) / S, q(.010, -.085, .24) / S, q(.004, -.045, .325) / S], [.066 / S, .064 / S, .056 / S, .020 / S], "kaki" + h, "kulitlembu", .010)

# ---- kepala: tudung kain, topeng, jamang, sumping, rambut ijuk
p.kini = "kepala"
E = lambda c, r, t, b, k, **o: p.elips(Q_(*c), np.array(r, F) * U, t, b, k * U, **o)
T_ = lambda c, r, t, b, k, **o: p.rantai([Q_(*x) for x in c], [x * U for x in r], t, b, k * U, **o)
E((0, .10, .60), (.335, .42, .40), "kepalaO", "tudung", 0)
E((0, .09, .34), (.27, .30, .34), "kepalaO", "tudung", .12)
T_([(-.30, .02, .06), (0, -.05, -.08), (.30, .02, .06)], [.13, .15, .13], "leherO", "tudung", .10)


def bentuk_topeng(P):
    Q = (P - K) / U
    q = (Q - np.array((0, -.05, .46), F)) / np.array((.372, .350, .55), F)
    a = np.linalg.norm(q, axis=1)
    d = (a - 1) * .350
    # dagu meruncing
    d = d + .10 * tangga(.25, -.05, Q[:, 2]) * np.abs(Q[:, 0]) / .3
    return np.maximum(d, Q[:, 1] + .05) * U * .85


p.kini = "muka"
p.fungsi(bentuk_topeng, K - np.array((.42, .46, .14)) * U, K + np.array((.42, .04, 1.04)) * U, "kepalaO", "topeng", .01 * U)
for s in (-1, 1):
    T_([(s * .035, -.375, .605), (s * .13, -.375, .640), (s * .24, -.305, .610)], [.020, .026, .012], "kepalaO", "topeng", .055)
    E((s * .150, -.352, .520), (.098, .050, .050), "kepalaO", "topeng", .05)
    E((s * .185, -.300, .330), (.080, .060, .085), "kepalaO", "topeng", .08)
    E((s * .034, -.425, .330), (.026, .030, .022), "kepalaO", "topeng", .016)
T_([(0, -.368, .600), (0, -.420, .470), (0, -.480, .350)], [.024, .026, .031], "kepalaO", "topeng", .04)
T_([(-.095, -.350, .214), (-.035, -.386, .212), (0, -.384, .205), (.035, -.386, .212), (.095, -.350, .214)], [.010, .020, .017, .020, .010], "kepalaO", "topeng", .015)
T_([(-.070, -.352, .176), (0, -.380, .160), (.070, -.352, .176)], [.010, .024, .010], "kepalaO", "topeng", .015)
E((0, -.300, .035), (.100, .070, .070), "kepalaO", "topeng", .10)
p.kini = "kepala"
# jamang: lima daun emas berukir di atas dahi
lingk = lambda a, r=.375: (math.sin(a) * r, -math.cos(a) * r * 1.04 + .03)
daun2 = garis_lengkung([(-.105, 0), (-.120, .10), (-.070, .13), (-.085, .22), (-.030, .25), (0, .40), (.030, .25), (.085, .22), (.070, .13), (.120, .10), (.105, 0), (0, -.03)], 4)
for a, t in ((0, 1.18), (.62, .92), (-.62, .92), (1.18, .70), (-1.18, .70)):
    x, y = lingk(a)
    d, o = np.array((math.sin(a), -math.cos(a), 0)), np.array((math.cos(a), math.sin(a), 0))
    v = satuan(np.array((0, 0, 1.0)) + d * .22)
    p.lembar(daun2 * t * U, "kepalaO", "emas", O=Q_(x, y, .855), U=o, V=v, W=satuan(np.cross(o, v)) * (1 if np.cross(o, v) @ d > 0 else -1), tinggi=lambda u, v: -2.4 * u * u / U + .10 * v * v / U, tebal=.020 * U, k=.012 * U)
    E((x * 1.05, y * 1.05, .885 + .05 * t), (.030, .030, .036), "kepalaO", "bara" if a == 0 else "emas", .01)
p.cincin(Q_(0, .035, .845), .378 * U, .038 * U, "kepalaO", "emas", .010 * U, putar(x=-.06) @ np.diag((.97, 1.06, 1)).astype(float), pipih=.62)
p.cincin(Q_(0, .035, .790), .372 * U, .017 * U, "kepalaO", "emas", .008 * U, putar(x=-.06) @ np.diag((.98, 1.07, 1)).astype(float))
sump = garis_lengkung([(0, -.10), (.09, -.03), (.19, .06), (.14, .13), (.27, .24), (.17, .28), (.24, .46), (.08, .36), (.02, .22), (-.06, .08)], 4)
for s in (-1, 1):
    p.lembar(sump * U, "kepalaO", "emas", O=Q_(s * .365, .02, .42), U=(s * .16, .98, 0), V=(s * .10, 0, 1), W=(s * .98, -.16, -.1), tebal=.018 * U, k=.012 * U)
    T_([(s * .375, .02, .33), (s * .385, .03, .16), (s * .375, .03, .0)], [.016, .026, .004], "kepalaO", "songket", .01)
# rambut ijuk: dari ubun-ubun, tersapu angin ke belakang
rng = np.random.default_rng(5)
for i in range(24):
    a = (i % 12 - 5.5) / 5.5
    t = i // 12
    b = rng.uniform(-1, 1, 4)
    ax = a * .27
    A = [(ax, .06 + .16 * t, 1.00 - abs(a) * .12 - .03 * t), (ax * 1.25, .42 + .12 * t, 1.10 - abs(a) * .22 - .16 * t + .05 * b[0]), (ax * 1.45 + .05 * b[1], .86 + .1 * t, .98 - abs(a) * .24 - .26 * t + .08 * b[2]), (ax * 1.6 + .10 * b[1], 1.38, .76 - abs(a) * .22 - .26 * t + .10 * b[3]), (ax * 1.7 + .16 * b[1], 1.95 + .3 * b[0], .66 - abs(a) * .16 - .22 * t + .18 * b[2])]
    T_(A, [.080, .096, .078, .048, .004], ["ijuk1", "ijuk1", "ijuk2", "ijuk2"], "ijuk", .02)
# ---- selendang lebar dari kedua bahu
p.kini = "kain"
Y0, Y1 = .055, 1.24
lebar_ = lambda v: .100 + .055 * tangga(.05, .8, v)


def tinggi_kain(u, v):
    w = np.interp(v, [Y0, Y1], [0, 1])
    return -.115 * w + .10 * w * w + (.004 + .013 * w) * np.sin(u / .034 + v * 6) + (.004 + .020 * w) * np.sin(v * 15 + u * 5) - .30 * np.maximum(np.abs(u) - .07, 0) * (1 - w)


def warna_kibar(P, L, N, ao, h):
    u, v, d = L[:, 0], L[:, 1], -L[:, 3]
    c = lebur(KIBAR, KIBAR2, np.clip(.2 + .8 * awan(P * 7), 0, 1))
    k = kawung(u, v, .052) * tangga(.030, .038, d) * tangga(1.08, 1.04, v)
    c = lebur(c, rgb(R3("#c98a34", "#e8dcb0")), .30 * k)
    c = lebur(c, rgb("#1a0a10"), tangga(.028, .025, d))
    c = lebur(c, EMAS, np.clip(puncak(d - .027, .0028) + puncak(d - .006, .004) + .9 * tangga(.026, .024, d) * tangga(.007, .009, d) * (np.sin((u + v) * 330) > .1), 0, 1))
    t = tumpal(u, 1.15 - v, .044, .085)
    c = lebur(c, EMAS, (t > .6) * .95)
    return c * kain_goyang(P) * (.5 + .5 * ao[:, None]), np.zeros(len(P)), np.full(len(P), .74)


p.bahan["kibar"] = (lambda P, L: tenun(P), warna_kibar)
g = [(-.092, Y0), (-.05, Y0 - .012), (.05, Y0 - .012), (.092, Y0), (.125, .30), (.150, .62), (.158, 1.05), (.150, Y1), (.10, Y1 - .035), (.052, Y1 + .02), (0, Y1 - .035), (-.052, Y1 + .02), (-.10, Y1 - .035), (-.150, Y1), (-.158, 1.05), (-.150, .62), (-.125, .30)]
p.lembar(g, "sel0", "kibar", O=D(0, .815, 0) * np.array((1, 0, 1)), U=(1, 0, 0), V=(0, 1, 0), W=(0, 0, 1), tinggi=tinggi_kain, tebal=.0048, k=.004)
p.jalur(lambda P: P[:, 1], [(.04, "dadaO"), (.10, "sel0"), (.30, "sel1"), (.52, "sel2"), (.72, "sel3"), (.94, "sel4")])
p.kini = "badan"
p.cincin(D(0, .845, .070), .108 / S, .046 / S, "dadaO", "songket", .008, putar(-.20), pipih=.85)
for s in (-1, 1):
    p.elips(D(s * .165, .845, -.02), np.array((.044, .020, .044)) / S, "dadaO", "emas", .003, putar(x=-.5))


# ================= gerak =================
def ombak(w, a, f, i, tunda=.55):
    return a * math.sin(f * w - i * tunda)


def kepak(w, kuat=1.0, f=3):
    """Sayap: pangkal memimpin, ujungnya menyusul; menekuk saat naik."""
    a = f * w
    b, l, j, u = (math.sin(a), math.sin(a - .55), math.sin(a - 1.05), math.sin(a - 1.5))
    r = {}
    for h, s in (("L", 1), ("R", -1)):
        r["sayap" + h] = (0, -s * (.10 + .50 * b) * kuat, s * .05 * math.cos(a) * kuat)
        r["lengan" + h] = (0, -s * (.02 + .24 * l) * kuat, s * (.05 + .07 * math.cos(a - .5)) * kuat)
        r["jari" + h] = (0, -s * (-.04 + .30 * j) * kuat, -s * (.04 + .08 * math.cos(a - .8)) * kuat)
        r["ujung" + h] = (0, -s * .30 * u * kuat, 0)
    return r


def diam(t):
    w = TAU * t
    r = kepak(w)
    a = math.sin(3 * w - .4)
    r.update({"geser": (0, 0, -.045 * a), "akar": (.035 * math.cos(3 * w), .05 * math.sin(w), .05 * math.sin(w + .8)), "dada": (-.03 * a, .02 * math.sin(w), .05 * math.sin(w))})
    for i in range(3):
        r[f"leher{i + 1}"] = (.05 * math.sin(3 * w + .5 - i * .4), 0, .07 * math.sin(w + .6 - i * .5))
    r["kepala"] = (-.10 * math.sin(3 * w - .7), .03 * math.sin(w), -.13 * math.sin(w + .1))
    r["rahang"] = (-.05 - .05 * math.sin(2 * w), 0, 0)
    for i in range(6):
        r[f"ekor{i + 1}"] = (.055 * math.sin(3 * w - .8 - i * .6), 0, .12 * math.sin(2 * w - i * .65))
    for h, s in (("L", 1), ("R", -1)):
        r["kdepan" + h] = (.08 * math.sin(3 * w + s * .4), 0, 0)
        r["cdepan" + h] = (.10 * math.sin(3 * w - .5 + s * .4), 0, 0)
        r["kblkg" + h] = (-.08 * math.sin(3 * w - .4 + s * .4), 0, 0)
        r["cblkg" + h] = (.10 * math.sin(3 * w - 1 + s * .4), 0, 0)
    # penunggang menahan ayunan naganya, lalu sekali menoleh lewat bahu kiri
    toleh = kunci(t, [(0, 0), (.46, 0), (.56, 1), (.74, 1), (.85, 0), (1, 0)])
    r.update({"pinggang": (.05 * a, -.04 * math.sin(w), .05 * toleh), "dadaO": (.06 * math.sin(3 * w - .9), .05 * math.sin(w + .4), -.04 * math.sin(w) + .22 * toleh), "leherO": (-.05 * a, 0, .25 * toleh), "kepalaO": (-.04 * math.sin(3 * w - 1.2), -.06 * toleh, .05 * math.sin(w + .5) + .62 * toleh)})
    for h in "LR":
        r["bahu" + h] = (.06 * math.sin(3 * w - .9), 0, -.16 * toleh)
        r["siku" + h] = (-.08 * math.sin(3 * w - .9), 0, 0)
        r["paha" + h] = (.03 * a, 0, 0)
    r["ijuk1"] = (.10 * math.sin(4 * w), 0, .07 * math.sin(3 * w) - .5 * toleh)
    r["ijuk2"] = (.16 * math.sin(4 * w - 1.0), 0, .12 * math.sin(3 * w - .8))
    for i in range(5):
        r[f"sel{i}"] = (.10 * math.sin(4 * w - i * .85) * (.5 + .25 * i), 0, .06 * math.sin(3 * w - i * .7))
    return r


def serang(t):
    """Naga menarik leher lalu menyentak maju dengan mulut terbuka; penunggangnya menunjuk ke depan."""
    a = kunci(t, [(0, 0), (.42, -1), (.54, 1), (.72, .9), (1, 0)])
    m, d = max(a, 0), max(-a, 0)
    r = {"geser": (0, .10 * d - .10 * m, .02 * d), "dada": (.06 * a, 0, 0), "leher1": (.10 * m - .26 * d, 0, 0), "leher2": (.08 * m - .22 * d, 0, 0), "leher3": (-.05 * m + .10 * d, 0, 0), "kepala": (-.12 * m + .30 * d, 0, 0), "rahang": (.50 * m, 0, 0)}
    r.update({"dadaO": (.16 * m - .10 * d, 0, .20 * m), "kepalaO": (-.12 * m, 0, -.14 * m), "bahuR": (-.55 * m, .10 * m, -.30 * m), "sikuR": (-.35 * m, 0, .25 * m), "ijuk1": (-.2 * a, 0, 0), "ekor1": (-.10 * a, 0, 0), "ekor2": (-.10 * a, 0, 0)})
    for h, s in (("L", 1), ("R", -1)):
        r["sayap" + h] = (0, -s * (.34 * d - .20 * m), s * .10 * a)
        r["lengan" + h] = (0, -s * .10 * d, 0)
    return r


def raung(t):
    """Menengadah dan meraung, sayap terkembang; penunggangnya menegakkan badan."""
    a = kunci(t, [(0, 0), (.22, -.35), (.42, 1), (.78, .95), (1, 0)])
    m, g = max(a, 0), math.sin(t * 64) * .012 * max(a, 0)
    r = {"dada": (-.12 * a, g, 0), "leher1": (-.22 * a, 0, 0), "leher2": (-.18 * a, 0, 0), "leher3": (.05 * a, 0, g), "kepala": (.18 * a + g, 0, 0), "rahang": (.62 * m, 0, 0), "dadaO": (-.06 * a, 0, 0), "kepalaO": (-.10 * a, 0, 0)}
    for h, s in (("L", 1), ("R", -1)):
        r["sayap" + h] = (0, -s * .30 * a, -s * .12 * a)
    return r


KLIPS = lambda T: [klip(T, "diam", 5.4, 14, diam), klip(T, "serang", 1.8, 16, serang), klip(T, "raung", 2.4, 14, raung)]
OG, OS = np.array((0, -.425, .300)), .66
if PASUKAN:
    # makhluk 3,5 m: ditarik mengecil supaya rentangnya tetap mendekati lubang tabrakannya
    K_, G_ = .74, np.array((0, .12, -.02))
    T_L = dict(skala=OS * K_, geser=OG * K_ + G_, induk="dada")
    LAPIS = [Lapis(n, 1150, .0095, "badan", .8, .0040, .012, .07, 260, skala=K_, geser=G_), Lapis(n, 950, .0060, "kepala", 1.6, .0030, .009, .05, 220, skala=K_, geser=G_), Lapis(n, 760, .0090, "sayap", .7, .0045, .012, .05, 220, skala=K_, geser=G_),
             Lapis(p, 1050, .0042, "badan", 2.0, .0018, .006, .020, 110, **T_L), Lapis(p, 620, .0030, "kepala", 2.6, .0014, .0045, .018, 60, **T_L), Lapis(p, 380, .0024, "muka", 5.0, .0010, .0035, .018, 26, **T_L), Lapis(p, 190, .0040, "kain", 1.5, .0020, .0060, .02, 24, **T_L)]
else:
    LAPIS = [Lapis(n, 4700, .0085, "badan", .92, .0030, .010, .07), Lapis(n, 4100, .0050, "kepala", 1.7, .0022, .007, .05), Lapis(n, 3000, .0085, "sayap", .78, .0035, .010, .05),
             Lapis(p, 5700, .0036, "badan", 2.3, .0013, .005, .020, skala=OS, geser=OG, induk="dada"), Lapis(p, 2700, .0026, "kepala", 2.9, .0010, .0035, .018, skala=OS, geser=OG, induk="dada"), Lapis(p, 2300, .0019, "muka", 4.6, .0007, .0028, .018, skala=OS, geser=OG, induk="dada"), Lapis(p, 1200, .0036, "kain", 1.5, .0013, .0045, .02, skala=OS, geser=OG, induk="dada")]
    LIHAT = [((-1.9, -3.9, 1.5), (0, -.1, .12)), ((3.6, -.9, 1.0), (0, .1, .12)), ((-.62, -1.75, .72), (0, -.42, .42)), ((-1.05, -2.55, .72), (0, -1.35, .42)), ((1.9, 3.4, 1.7), (0, .1, .1)), ((0, -1.2, .62), (0, -.45, .60)), ((.5, .35, .95), (0, -.40, .50))]
    if __name__ == "__main__":
        jalankan("sitopeng", LAPIS, KLIPS, 2048, 1024, LIHAT, 78, 50)
