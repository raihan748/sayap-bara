"""Sang Gerhana: Kala Rahu, kepala raksasa yang menelan matahari; rambutnya korona, matanya cincin gerhana."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pahat import *

p = Pahat("gerhana")
p.ao = 1.1
UNGU1, UNGU2, UNGU3, BARA, EMAS = rgb("#241b3d"), rgb("#4a3a74"), rgb("#7a66ad"), rgb("#ffae3d"), rgb("#d9a441")
KOR = 7  # ruas rambut korona yang bergerak sendiri-sendiri
MATA, RM = np.array((.265, -.505, .215)), .165

for n, i, q in [("akar", None, (0, .05, 0)), ("kepala", "akar", (0, .10, -.05)), ("rahang", "kepala", (0, .06, -.22)), ("lidah1", "rahang", (0, -.20, -.42)), ("lidah2", "lidah1", (0, -.62, -.60))]:
    p.sendi(n, i, q)
for n, s in (("L", 1), ("R", -1)):
    p.sendi("kelopak" + n, "kepala", MATA * (s, 1, 1))
    p.sendi("alis" + n, "kepala", (s * .20, -.52, .42))
for i in range(KOR):
    a = (i / (KOR - 1) - .5) * 2 * 2.15
    p.sendi(f"korA{i}", "kepala", (math.sin(a) * .58, .18, .08 + math.cos(a) * .56))
    p.sendi(f"korB{i}", f"korA{i}", (math.sin(a) * .94, .26, .08 + math.cos(a) * .92))
T0 = np.array((1.13, -.36, -.40))
JARI = [((.115, 0, .10), .40), ((.038, 0, .14), .46), ((-.042, 0, .13), .43), ((-.118, 0, .09), .35)]
for n, s in (("L", 1), ("R", -1)):
    S = np.array((s, 1, 1))
    p.sendi("lengan" + n, "akar", T0 * S + (s * .06, .34, -.46))
    p.sendi("tangan" + n, "lengan" + n, T0 * S + (0, .02, -.16))
    for j, (o, _) in enumerate(JARI):
        p.sendi(f"jari{n}{j}", "tangan" + n, T0 * S + np.array(o) * S)
    p.sendi("jempol" + n, "tangan" + n, T0 * S + (-s * .13, -.03, -.04))


def lengkung(Q, n=9):
    """Garis lembut lewat titik-titik `Q`."""
    Q = np.array(Q, float)
    E = np.concatenate([[2 * Q[0] - Q[1]], Q, [2 * Q[-1] - Q[-2]]])
    r = []
    for u in np.linspace(0, len(Q) - 1, n):
        i = min(int(u), len(Q) - 2)
        k, (a, b, c, d) = u - i, E[i:i + 4]
        r.append(.5 * (2 * b + (c - a) * k + (2 * a - 5 * b + 4 * c - d) * k * k + (3 * b - a - 3 * c + d) * k ** 3))
    return r


# ---------- bahan
def retakan(P):
    a, b = sel(P * 2.7 + 5)
    return (b - a) + .07 * (awan(P * 11) - .5)


def ukir(P, L):
    """Batu malam: gompal, pori, dan retakan tempat cahaya yang ditelannya merembes."""
    r = (1 - tangga(.0, .06, retakan(P))) * tangga(.46, .60, awan(P * 1.6 + 2))
    c, _ = sel(P * 5.2 + 1, .8)
    gompal = tangga(.58, .66, awan(P * 2.9 + 3, 2)) * np.clip(.7 - c, 0, 1)
    return .010 * (awan(P * 9) - .5) + .005 * (awan(P * 36, 2) - .5) - .026 * r - .022 * gompal


def warna_batu(P, L, N, ao, h):
    r = (1 - tangga(.0, .034, retakan(P))) * tangga(.48, .60, awan(P * 1.6 + 2))
    c = lebur(UNGU1, UNGU2, tangga(.3, .7, awan(P * 5)))
    c = lebur(c, UNGU3, .55 * tangga(.5, .8, awan(P * 17 + 4)) * tangga(-.2, .7, N[:, 2]))
    c = lebur(c, rgb("#120c22"), .65 * tangga(.004, -.018, h))
    c = lebur(c, rgb("#b0563a"), .35 * (1 - tangga(.02, .16, retakan(P))) * tangga(.46, .62, awan(P * 1.6 + 2)))
    return lebur(c, BARA, r), r * .95, .50 + .25 * awan(P * 12)


def ukir_wajah(P, L):
    return .45 * ukir(P, L) + .006 * gurat(P * np.array((6, 6, 12), F) + 2)


def garis_wajah(P):
    """Hiasan emas di dahi, pelipis, dan pipi: sulur kala pada gerbang candi."""
    x, z = np.abs(P[:, 0]), P[:, 2]
    u = np.sin((x * 1.15 + .06 * np.sin(z * 17)) * 30 + 2.4 * np.sin((z - .1) * 9))
    return tangga(.80, .95, u) * tangga(.34, .46, x) * tangga(.70, .52, x) * tangga(-.24, -.10, z) * tangga(-.05, -.18, P[:, 1])


def warna_wajah(P, L, N, ao, h):
    c, e, k = warna_batu(P, L, N, ao, h)
    g = garis_wajah(P)
    return lebur(c, rgb("#c98a35"), g * .85), np.maximum(e, .30 * g), k * (1 - .4 * g)


def warna_mata(P, L, N, ao, h):
    """Cincin gerhana: hitam di tengah, korona menyala, lalu bara redup."""
    s = np.sign(P[:, 0])
    r = np.hypot(L[:, 0] + s * .018, L[:, 2] + .012) / RM
    a = np.arctan2(L[:, 2], L[:, 0])
    lidah = .06 * np.sin(a * 9) * np.sin(a * 5 + 1)
    inti = tangga(.30, .345, r)
    k = inti * tangga(.80 + lidah, .42, r)
    c = lebur(rgb("#07040d"), rgb("#5a2417"), inti)
    c = lebur(c, rgb("#ff9a2e"), k)
    c = lebur(c, rgb("#fff1c4"), inti * tangga(.48, .36, r))
    return c, np.clip(.98 * k + .12 * inti, 0, 1), np.full(len(P), .16)


def alur_api(P, L):
    return .020 * (np.abs(np.sin(L[:, 3] * 2.5 + L[:, 2] * 7)) - .5) * tangga(.005, .05, L[:, 4]) + .004 * (awan(P * 24, 2) - .5)


def warna_api(P, L, N, ao, h):
    """Korona: ungu malam di pangkal, bara di tengah, keemasan di ujung."""
    r = np.linalg.norm(P - np.array((0, .1, .05), F), axis=1)
    t = tangga(.60, 1.36, r + .10 * (awan(P * 6) - .5))
    alur = tangga(.004, -.008, h)
    c = lebur(rgb("#2a1748"), rgb("#8c2458"), tangga(.0, .28, t))
    c = lebur(c, rgb("#ee5a1e"), tangga(.22, .55, t))
    c = lebur(c, rgb("#ffc85a"), tangga(.58, .95, t))
    return c, np.clip(.85 * tangga(.12, .8, t) + .45 * alur * tangga(.0, .3, t), 0, 1), np.full(len(P), .5)


def warna_alis(P, L, N, ao, h):
    t = tangga(.10, .62, L[:, 2])
    c = lebur(rgb("#3a1645"), rgb("#d8401c"), tangga(.0, .55, t))
    return lebur(c, rgb("#ffbf4d"), tangga(.5, 1.0, t)), .10 + .75 * t, np.full(len(P), .45)


def ukiran(P, L):
    q = P * 19
    u = np.sin(q[:, 0] + 1.6 * np.sin(q[:, 2] * .9)) * np.sin(q[:, 2] + 1.6 * np.sin(q[:, 0] * .8 + q[:, 1]))
    return .012 * tangga(.0, .5, np.abs(u))


def jamang(P, L):
    """Daun mahkota: urat memanjang dan tepi yang menebal."""
    return .010 * tangga(-.3, .7, np.sin(L[:, 3] * 9)) * tangga(.0, .04, L[:, 2]) + .006 * tangga(.0, .6, np.sin(L[:, 2] * 70))


def gelang(P, L):
    u = np.arctan2(L[:, 1], L[:, 0]) * np.hypot(L[:, 0], L[:, 1]) / .085
    v = L[:, 2] / .034
    f = lambda x: np.abs(x - np.round(x))
    ketupat = np.clip(1 - f(u) * 2.4 - np.abs(v) * .95, 0, 1)
    manik = np.clip(1 - (f(u * 3) * 2.2) ** 2 - ((np.abs(v) - 1.15) * 2.4) ** 2, 0, 1) ** .5
    return .019 * tangga(.05, .3, ketupat) - .009 * tangga(.55, .75, ketupat) + .013 * manik - .008


def warna_emas(P, L, N, ao, h):
    c = lebur(rgb("#5b3516"), EMAS, tangga(-.004, .010, h) * (.55 + .45 * ao))
    c = lebur(c, rgb("#ffe7a8"), .45 * tangga(.006, .014, h))
    return c, .10 * tangga(.004, .012, h), .30 + .15 * awan(P * 20)


def warna_gigi(P, L, N, ao, h):
    c = lebur(rgb("#8d7a5c"), rgb("#efe3c4"), tangga(.25, .7, awan(P * 14)) * (.35 + .65 * ao))
    return c, np.zeros(len(P)), np.full(len(P), .30)


def warna_kuku(P, L, N, ao, h):
    t = tangga(.02, .15, L[:, 2])
    return lebur(rgb("#1a1129"), rgb("#e9a94a"), t), .35 * t, np.full(len(P), .25)


def warna_mulut(P, L, N, ao, h):
    """Rongga mulut makin ke dalam makin terang: di sana matahari yang pernah ditelannya."""
    t = tangga(-.50, -.12, P[:, 1])
    c = lebur(rgb("#2b0d1f"), rgb("#8f2417"), t)
    c = lebur(c, rgb("#ff8a2a"), tangga(.55, 1, t) * (.6 + .4 * awan(P * 9)))
    return c, .12 + .60 * t * t, np.full(len(P), .45)


def warna_surya(P, L, N, ao, h):
    g = tangga(.35, .75, awan(P * 13))
    return lebur(rgb("#ff7a1c"), rgb("#fff0b8"), g), np.full(len(P), 1.0), np.full(len(P), .8)


def warna_lidah(P, L, N, ao, h):
    t = tangga(.05, .72, L[:, 2])
    c = lebur(rgb("#6b1730"), rgb("#d8362a"), t)
    c = lebur(c, rgb("#ffb347"), .8 * tangga(.80, 1.0, t))
    return c, .10 + .5 * tangga(.7, 1, t), np.full(len(P), .28)


p.bahan = dict(batu=(ukir, warna_batu), wajah=(ukir_wajah, warna_wajah), mata=(None, warna_mata), api=(alur_api, warna_api), alis=(alur_api, warna_alis), gelap=(None, lambda P, L, N, ao, h: (np.tile(rgb("#160d28"), (len(P), 1)), np.zeros(len(P)), np.full(len(P), .8))), emas=(ukiran, warna_emas), jamang=(jamang, warna_emas), gelang=(gelang, warna_emas),
               gigi=(None, warna_gigi), kuku=(None, warna_kuku), mulut=(lambda P, L: .010 * np.sin(P[:, 1] * 60) * tangga(-.45, -.2, P[:, 1]), warna_mulut), surya=(None, warna_surya),
               lidah=(lambda P, L: -.012 * tangga(.03, .0, np.abs(P[:, 0])) + .003 * (awan(P * 40, 2) - .5), warna_lidah))

# ---------- kepala: tengkorak bulat seperti cakram gerhana, moncong lebar
p.elips((0, .06, .12), (.70, .56, .62), "kepala", "wajah", 0)
p.elips((0, -.26, .00), (.55, .36, .30), "kepala", "wajah", .14)
for s in (-1, 1):
    p.elips((s * .40, -.40, -.05), (.20, .19, .17), "kepala", "wajah", .08)  # pipi
    p.elips((s * .27, -.42, .22), (.21, .15, .19), "kepala", "wajah", .06)
# rongga mulut, tenggorokan, dan bara matahari di dalamnya
p.elips((0, -.46, -.36), (.45, .46, .235), "kepala", "mulut", .03, kurang=True)
p.elips((0, -.02, -.30), (.24, .22, .18), "kepala", "mulut", .03, kurang=True)
p.elips((0, .20, -.42), (.50, .20, .36), "kepala", "mulut", .05)  # dinding tenggorokan
p.elips((0, .02, -.31), (.185, .15, .150), "kepala", "surya", .01)
# cungkil rongga mata, lalu bola mata dan kelopaknya
for n, s in (("L", 1), ("R", -1)):
    c = MATA * (s, 1, 1)
    p.elips(c + (0, -.03, 0), RM * 1.10, "kepala", "wajah", .03, kurang=True)
    p.elips(c, RM, "kepala", "mata", .0)
    p.cincin(c + (0, -.035, 0), RM * 1.10, .034, "kepala", "wajah", .025, poros((s * .28, -1, .02)))
    # alis api: tiga lidah menyapu ke atas dan ke luar
    p.rantai([(s * .055, -.655, .335), (s * .20, -.665, .425), (s * .37, -.585, .500), (s * .54, -.44, .640), (s * .60, -.40, .800)], [.050, .084, .078, .052, .006], "alis" + n, "alis", .025)
    p.rantai([(s * .26, -.63, .47), (s * .40, -.53, .61), (s * .43, -.50, .76)], [.052, .050, .006], "alis" + n, "alis", .02)
    p.rantai([(s * .14, -.66, .43), (s * .25, -.58, .57), (s * .26, -.56, .70)], [.044, .042, .006], "alis" + n, "alis", .02)
    # telinga runcing, sumping, dan subang
    p.rantai([(s * .64, -.02, .10), (s * .80, .02, .20), (s * .97, .10, .42)], [.13, .115, .012], "kepala", "wajah", .06, pipih=((0, 1, 0), 2.0))
    p.elips((s * .80, -.055, .19), (.085, .05, .12), "kepala", "gelap", .02, kurang=True)
    p.cincin((s * .735, -.05, -.10), .082, .034, "kepala", "gelang", .012, poros((s * .5, -1, 0)))
    p.elips((s * .735, -.065, -.10), (.055, .045, .055), "kepala", "surya", .006)
    # kerut moncong dan cuping hidung
    p.elips((s * .115, -.735, .005), (.098, .090, .078), "kepala", "wajah", .035)
    p.elips((s * .105, -.815, -.018), (.040, .036, .032), "kepala", "gelap", .012, kurang=True)
    for i in range(3):
        p.rantai([(s * .16, -.70 + .03 * i, .115 - .035 * i), (s * .30, -.655 + .02 * i, .055 - .055 * i), (s * .42 + s * .02 * i, -.54, .03 - .075 * i)], [.018, .026, .012], "kepala", "wajah", .022)
p.rantai([(0, -.60, .34), (0, -.70, .19), (0, -.785, .055)], [.060, .074, .100], "kepala", "wajah", .05)
p.elips((0, -.655, .465), (.062, .045, .085), "kepala", "surya", .008)  # permata dahi
p.cincin((0, -.660, .465), .078, .020, "kepala", "gelang", .008, poros((0, -1, .22)))

# ---------- bibir atas, gigi, dan taring
p.elips((0, -.76, -.075), (.075, .05, .07), "kepala", "wajah", .04)
p.rantai([(-.50, -.36, -.30), (-.40, -.60, -.185), (-.20, -.765, -.130), (0, -.80, -.150), (.20, -.765, -.130), (.40, -.60, -.185), (.50, -.36, -.30)], [.045, .062, .066, .056, .066, .062, .045], "kepala", "wajah", .035)
for s in (-1, 1):
    for x, y, l, r in ((.052, -.755, .115, .050), (.150, -.745, .125, .049), (.335, -.625, .115, .044), (.415, -.525, .10, .038)):
        p.rantai([(s * x, y, -.175), (s * x, y - .005, -.175 - l)], [r, r * .55], "kepala", "gigi", .006)
    p.rantai([(s * .240, -.705, -.165), (s * .252, -.755, -.300), (s * .262, -.735, -.425)], [.062, .044, .004], "kepala", "gigi", .008)
    # gading babi hutan yang melengkung dari sudut mulut
    p.rantai([(s * .47, -.44, -.30), (s * .60, -.56, -.33), (s * .70, -.60, -.20), (s * .72, -.57, -.02)], [.062, .058, .042, .004], "kepala", "gigi", .01)
    p.cincin((s * .555, -.52, -.325), .052, .020, "kepala", "gelang", .008, poros((s * .8, -.6, -.1)))

# ---------- rahang bawah, janggut api, lidah
p.rantai([(-.50, -.18, -.34), (-.46, -.44, -.62), (-.24, -.66, -.735), (0, -.71, -.755), (.24, -.66, -.735), (.46, -.44, -.62), (.50, -.18, -.34)], [.115, .108, .108, .112, .108, .108, .115], "rahang", "wajah", .05)
p.elips((0, -.24, -.66), (.42, .42, .14), "rahang", "wajah", .06)
p.elips((0, -.33, -.555), (.36, .33, .095), "rahang", "mulut", .02, kurang=True)
for s in (-1, 1):
    for x, y, l, r in ((.055, -.700, .10, .044), (.150, -.680, .105, .043), (.425, -.470, .075, .034)):
        p.rantai([(s * x, y, -.675), (s * x, y - .002, -.675 + l)], [r, r * .5], "rahang", "gigi", .006)
    p.rantai([(s * .285, -.610, -.680), (s * .345, -.650, -.565), (s * .385, -.640, -.440)], [.056, .038, .004], "rahang", "gigi", .008)
for i in range(7):  # janggut
    x = (i - 3) / 3
    l = .34 - .16 * abs(x)
    p.rantai([(x * .36, -.60 + .22 * x * x, -.80 + .08 * x * x), (x * .42 + .02 * (i % 2), -.62 + .20 * x * x, -.80 - l * .5), (x * .40 + .06 * math.sin(i * 2.1), -.56 + .20 * x * x, -.80 - l)], [.072, .056, .005], "rahang", "api", .03)
p.rantai([(0, -.12, -.53), (0, -.42, -.55), (0, -.70, -.60), (.01, -.86, -.71), (.03, -.90, -.88), (.02, -.86, -1.03)], [.10, .115, .108, .088, .060, .005], ["lidah1", "lidah1", "lidah2", "lidah2", "lidah2"], "lidah", .01, pipih=((0, -.45, .89), 2.1))

# ---------- mahkota jamang
p.cincin((0, .02, .50), .585, .052, "kepala", "gelang", .012, putar(.30), pipih=.60)
for i in range(7):
    a = (i - 3) / 3 * 1.12
    b = 1 - .30 * abs(i - 3) / 3
    c = np.array((math.sin(a) * .59, .03 - math.cos(a) * .575, .60 + .05 * math.cos(a)))
    o = np.array((math.sin(a), -math.cos(a), 0))
    q = lengkung([c - (0, 0, .03), c + (0, 0, .10 * b), c + o * .015 + (0, 0, .24 * b), c + o * .06 + (0, 0, .46 * b)], 6)
    p.rantai(q, np.array([.098, .122, .112, .078, .040, .004]) * b, "kepala", "jamang", .012, pipih=(tuple(o), 2.7))
    p.elips(c + o * .035 + (0, 0, .085 * b), .046 * b, "kepala", "surya", .006)
    p.cincin(c + o * .038 + (0, 0, .085 * b), .056 * b, .014, "kepala", "emas", .006, poros(tuple(o)))

# ---------- korona: lidah-lidah api di sekeliling kepala
rng = np.random.default_rng(11)
for lapis, (banyak, r0, r1, pj, y0, tebal) in enumerate(((19, .50, .74, .74, .14, .108), (18, .46, .68, .50, .28, .092), (12, .44, .60, .30, .06, .080))):
    for i in range(banyak):
        u = (i + (.5 if lapis == 1 else 0)) / (banyak - 1 if lapis != 1 else banyak)
        a = (u - .5) * 2 * (2.20 if lapis < 2 else 1.95)
        k = min(KOR - 1, int(u * KOR))
        l = pj * (.80 + .40 * rng.random()) * (1.12 - .26 * abs(u - .5) * 2) * (1.12 if i % 2 == 0 else .80)
        e, t = np.array((math.sin(a), 0, math.cos(a))), np.array((math.cos(a), 0, -math.sin(a)))
        g = (1 if (i + lapis) % 2 else -1) * (.075 + .05 * rng.random()) * l / .6
        o = np.array((0, y0, .08))
        q = lengkung([o + e * r0, o + e * r1 + t * g * .7, o + e * (r1 + l * .42) - t * g * 1.0 + (0, .05, 0), o + e * (r1 + l * .76) + t * g * .5 + (0, .09, 0), o + e * (r1 + l) + t * g * 2.4 + (0, .08, 0)], 9)
        j = np.interp(np.linspace(0, 1, 9), (0, .25, .5, .8, 1), (tebal, tebal * 1.02, tebal * .66, tebal * .28, .004))
        p.rantai(q, j, [f"korA{k}"] * 4 + [f"korB{k}"] * 4, "api", .028, pipih=((0, 1, 0), 1.5))

# ---------- tangan yang melayang: telapak menghadap ke depan, jari mencakar
for n, s in (("L", 1), ("R", -1)):
    S = np.array((s, 1, 1))
    c = T0 * S
    p.rantai([c + (s * .10, .52, -.86), c + (s * .10, .40, -.62), c + (s * .05, .20, -.38), c + (0, .04, -.16)], [.006, .07, .105, .098], "lengan" + n, "batu", .03)
    for j, (dx, dy, dz) in enumerate(((.10, .10, -.10), (-.09, .06, -.05), (.02, .16, .02))):  # lengannya menguap menjadi api
        p.rantai([c + (s * .05, .22, -.40), c + (s * (.07 + dx), .40 + dy, -.62 + dz), c + (s * (.05 + dx * 1.7), .58 + dy, -.74 + dz * 2.4)], [.075, .05, .005], "lengan" + n, "api", .03)
    p.cincin(c + (0, .035, -.165), .112, .042, "tangan" + n, "gelang", .012, poros((0, -.14, 1)), pipih=.62)
    p.elips(c + (0, .01, -.01), (.160, .088, .150), "tangan" + n, "batu", .04)
    p.elips(c + (s * .0, -.055, -.03), (.085, .045, .075), "tangan" + n, "surya", .012)  # mata telapak
    p.cincin(c + (0, -.070, -.03), .092, .018, "tangan" + n, "gelang", .008, poros((0, -1, 0)))
    for j, (o, l) in enumerate(JARI):
        b = c + np.array(o) * S
        lr = o[0] * s * .9
        A = [b, b + (lr * .28, -.015, l * .40), b + (lr * .46, -.105, l * .70)]
        p.rantai(A, [.060, .054, .047], f"jari{n}{j}", "batu", .02)
        p.elips(A[1] + (0, .012, 0), (.060, .056, .052), f"jari{n}{j}", "batu", .014)
        p.rantai([A[2] + (0, .006, -.02), A[2] + (lr * .10, -.055, l * .24), A[2] + (lr * .06, -.165, l * .46), A[2] + (0, -.30, l * .52)], [.043, .038, .023, .003], f"jari{n}{j}", "kuku", .008)
    b = c + (-s * .13, -.03, -.04)
    A = [b, b + (-s * .11, -.055, .07), b + (-s * .15, -.13, .17)]
    p.rantai(A, [.066, .058, .049], "jempol" + n, "batu", .025)
    p.rantai([A[2] + (0, .01, -.015), A[2] + (-s * .015, -.07, .09), A[2] + (s * .02, -.17, .16), A[2] + (s * .06, -.26, .17)], [.045, .036, .021, .003], "jempol" + n, "kuku", .008)


# ---------- kelopak: lempeng lepas, karena kulit yang menyatu dengan bola mata akan menyeret gambarnya saat turun
def kelopak(p):
    e = np.radians(np.concatenate([[20, 20, 23, 27, 32], np.linspace(40, 165, 12)]))
    r = RM * np.array([.985, 1.07, 1.115, 1.105, 1.07] + [1.055] * 12)
    warna = [rgb("#1a1129"), rgb("#1a1129"), EMAS, EMAS * .7, UNGU1] + [lebur(UNGU2, UNGU1, i / 11) for i in range(12)]
    f = np.radians(np.linspace(-86, 86, 21))
    m, n = len(e), len(f)
    N0 = np.stack([np.tile(np.sin(f), (m, 1)), -np.cos(f)[None] * np.cos(e)[:, None], np.cos(f)[None] * np.sin(e)[:, None]], 2)
    I = []
    for i in range(m - 1):
        for j in range(n - 1):
            k = i * n + j
            I += [k, k + 1, k + n + 1, k, k + n + 1, k + n]
    P, W, T = [], [], []
    for s, c in ((1, "L"), (-1, "R")):
        P.append((MATA * (s, 1, 1) + N0 * r[:, None, None]).reshape(-1, 3))
        W.append(np.repeat(np.array(warna), n, 0))
        T.append(np.full(m * n, p.no["kelopak" + c]))
    I = np.array(I)
    u, v, w = P[0][I[0::3]], P[0][I[1::3]], P[0][I[2::3]]
    if (np.cross(v - u, w - u) * (u - MATA)).sum() < 0:  # muka luar menghadap ke luar
        I = I.reshape(-1, 3)[:, ::-1].ravel()
    P, k = np.concatenate(P), 2 * m * n
    Tt, B = np.zeros((k, 4), np.uint8), np.zeros((k, 4), np.uint8)
    Tt[:, 0], B[:, 0] = np.concatenate(T), 255
    ao = np.tile(np.repeat(np.interp(np.degrees(e), (20, 60, 100), (1, .85, .45)), n), 2)
    return dict(P=P, N=np.tile(N0.reshape(-1, 3), (2, 1)), W=np.clip(np.concatenate(W), 0, 1), U=np.zeros((k, 2)), bahan=np.ones(k), pijar=np.zeros(k), I=np.concatenate([I, I + m * n]), C=ao, T=Tt, B=B)


p.tambahan.append(kelopak)


# ---------- gerak
def korona(w, k, mekar=0.0, getar=0.0):
    """Lidah api meliuk bergiliran; `mekar` mendorongnya keluar."""
    r = {}
    for i in range(KOR):
        a = (i / (KOR - 1) - .5) * 2 * 2.15
        g = getar * math.sin(i * 2.3)
        r[f"korA{i}"] = (-.22 * mekar * math.cos(a) + .5 * g, k * .085 * math.sin(w + i * 1.7) + g, .22 * mekar * math.sin(a) + k * .05 * math.sin(w - i * 1.1))
        r[f"korB{i}"] = (-.20 * mekar * math.cos(a), k * .17 * math.sin(w - .9 + i * 1.7) + 1.4 * g, .20 * mekar * math.sin(a) + k * .10 * math.sin(w - 1.2 - i * 1.1))
    return r


def cakar(n, s, kepal, sebar=0.0):
    """Jari menutup saat `kepal` 1, melentik saat negatif."""
    r = {f"jari{n}{j}": (.62 * kepal, s * sebar * (.5 - j / 3) * .5, 0) for j in range(4)}
    r["jempol" + n] = (.35 * kepal, s * .45 * kepal, 0)
    return r


def diam(t):
    w = math.tau * t
    n, g = math.sin(w), math.sin(w + 1.2)
    kedip = max(0, 1 - abs(t - .62) / .045)
    kedip = kedip * kedip * (3 - 2 * kedip)
    r = korona(2 * w, 1) | {"geser": (.02 * g, 0, .05 * n), "akar": (.03 * g, .03 * math.sin(w + 2), 0), "kepala": (.05 * n, .04 * g, .09 * math.sin(w + 2.4)), "rahang": (-.20 + .09 * math.sin(2 * w + .4), 0, 0),
                            "lidah1": (.05 * g, 0, .05 * n), "lidah2": (.10 * math.sin(2 * w - .8), 0, .14 * math.sin(2 * w + .6))}
    for m, s, f in (("L", 1, 0), ("R", -1, 1.5)):
        r["kelopak" + m] = (.10 + .05 * g + 1.38 * kedip, 0, 0)
        r["alis" + m] = (.03 * g, s * .05 * math.sin(2 * w), 0)
        r["lengan" + m] = (.09 * math.sin(w + f), s * .07 * math.sin(w + f + .8), s * .08 * math.sin(w + f + 2))
        r["tangan" + m] = (.12 * math.sin(w + f - .7), s * .10 * math.sin(w + f), s * .07 * math.sin(w + f - 1.4))
        r |= {k: tuple(a + b for a, b in zip(v, (.10 * math.sin(2 * w + f - .5 * int(k[-1]) if k[-1].isdigit() else w), 0, 0))) for k, v in cakar(m, s, .12).items()}
    return r


def serang(t):
    """Tangan ditarik, lalu mencakar bersama gigitan tepat pada 0,56."""
    a = kunci(t, [(0, 0), (.34, 1), (.44, 1.04), (.56, -.9), (.66, -.75), (.8, -.6), (1, 0)])
    m = kunci(t, [(0, 0), (.36, 1), (.49, 1.05), (.57, -.38), (.64, -.22), (.8, -.1), (1, 0)])
    b, f = max(a, 0), max(-a, 0)
    r = korona(0, 0, .8 * b - .5 * f, .10 * f * math.sin(t * 70)) | {"geser": (0, .16 * b - .34 * f, .05 * b - .04 * f), "kepala": (-.24 * b + .26 * f, 0, 0), "rahang": (.52 * m, 0, 0), "lidah1": (-.30 * max(m, 0), 0, 0), "lidah2": (-.35 * max(m, 0), 0, 0)}
    for n, s in (("L", 1), ("R", -1)):
        r["kelopak" + n] = (-.12 * b, 0, 0)
        r["alis" + n] = (.10 * f - .05 * b, -s * .14 * abs(a), 0)
        r["lengan" + n] = (-.45 * b + .62 * f, s * .10 * b, s * (.40 * b + .55 * f) * (1 if a > 0 else -1))
        r["tangan" + n] = (-.42 * b + .55 * f, -s * .30 * f, s * -.10 * f)
        r |= cakar(n, s, -.45 * b + 1.0 * f, .8 * b)
    return r


def raung(t):
    """Menelan: mulut menganga lebar, korona merekah, tangan terbuka memanggil cahaya."""
    a = kunci(t, [(0, 0), (.16, -.22), (.36, 1), (.80, 1), (1, 0)])
    g = math.sin(t * 88) * .014 * max(a, 0)
    r = korona(0, 0, 1.15 * a, 2.0 * g) | {"kepala": (-.26 * a + g, g, 0), "rahang": (.66 * max(a, 0) + .5 * min(a, 0) + 2 * g, 0, 0), "lidah1": (-.18 * a + 3 * g, 0, 0), "lidah2": (-.26 * a + 5 * g, 0, 4 * g), "geser": (0, .03 * a, .05 * a)}
    for n, s in (("L", 1), ("R", -1)):
        r["kelopak" + n] = (-.18 * a, 0, 0)
        r["alis" + n] = (-.14 * a, s * .06 * a, 0)
        r["lengan" + n] = (-.12 * a, s * .30 * a, s * .22 * a)
        r["tangan" + n] = (-.34 * a + 3 * g, s * .22 * a, 0)
        r |= cakar(n, s, -.50 * a, 1.0 * a)
    return r


def kenyang(t):
    """Kenyang cahaya: mulutnya mengatup, matanya terpejam, kedua tangannya terkulai tenang."""
    a = kunci(t, [(0, 0), (.38, 1), (.82, 1), (1, 0)])
    m = kunci(t, [(0, 0), (.10, .35), (.30, -1), (.86, -1), (1, 0)])
    n_ = .05 * math.sin(t * math.tau * 2) * a
    r = korona(0, 0, -.35 * a) | {"kepala": (.13 * a + n_ * .4, 0, .10 * a), "rahang": (.26 * m + n_ * .4, 0, 0), "lidah1": (.16 * a, 0, 0), "lidah2": (.22 * a, 0, 0), "geser": (0, 0, -.05 * a + .2 * n_)}
    for n, s in (("L", 1), ("R", -1)):
        r["kelopak" + n] = (1.34 * a, 0, 0)
        r["alis" + n] = (-.10 * a, s * .62 * a, 0)
        r["lengan" + n] = (.16 * a, -s * .12 * a, -s * .30 * a)
        r["tangan" + n] = (.35 * a, -s * .20 * a, 0)
        r |= cakar(n, s, .45 * a)
    return r


GERAK = lambda: [klip(p, "diam", 6, 16, diam), klip(p, "serang", 2.6, 30, serang), klip(p, "raung", 3.2, 24, raung), klip(p, "kenyang", 5, 16, kenyang)]
if __name__ == "__main__":
    if "intip" in sys.argv:
        intip(p, .014, os.path.join(AKAR, "trailer", "intip", p.nama), [((1.6, -5.4, .5), (0, 0, .02)), ((-.35, -3.0, .10), (0, -.1, .02))], (760, 760))
    else:
        panggang(p, 24000, .0095, 2048, .0026, .045, dekatkan((0, -.5, .1), .6, .25), GERAK())
