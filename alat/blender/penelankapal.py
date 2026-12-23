"""Penelan Kapal: gurita purba dengan tiang pinisi yang patah masih tertancap di punggungnya."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pahat import *

p = Pahat("penelankapal")
p.ao = 1.0
p.sendi("akar", None, (0, 0, -.1))
p.sendi("kepala", "akar", (0, .02, .1))
p.sendi("mantel", "kepala", (0, .14, .45))
p.sendi("ujung", "mantel", (0, .32, .95))
rng = np.random.default_rng(4)
LENGAN = []
for i in range(8):
    a = (i + .5) / 8 * math.tau - math.pi / 2
    depan = i in (0, 7)
    tinggi = i in (0, 7, 2, 5)
    e = [.35, .95, 1.2, .95, .15, -.8, -1.9] if depan else ([.1, .5, .95, 1.05, .5, -.4, -1.5] if tinggi else [-.35, -.42, -.18, .12, .5, 1.1, 2.0])
    q = np.array([math.cos(a) * .27, math.sin(a) * .25, -.1])
    T, h, l = [q], a, .30
    for j in range(7):
        h += (.16 if i % 2 else -.16) * (1 + .3 * rng.random()) * (1 if j < 4 else 1.8)
        ee = e[j] + .15 * (rng.random() - .5)
        T.append(T[-1] + l * np.array([math.cos(h) * math.cos(ee), math.sin(h) * math.cos(ee), math.sin(ee)]))
        l *= .93
    n = [f"t{i}{j}" for j in range(7)]
    for j in range(7):
        p.sendi(n[j], n[j - 1] if j else "akar", T[j])
    LENGAN.append((a, T, n))

GELAP, MERAH, PUCAT = rgb("#2a0d1c"), rgb("#8c2b33"), rgb("#d9a08c")


def bintil(P, L):
    a, b = sel(P * 13)
    return .014 * (awan(P * 5) - .5) + .012 * np.clip(1 - a * 1.7, 0, 1) ** 2 * tangga(.4, .6, awan(P * 3 + 2)) + .004 * (gurat(P * 16) - .5)


def cawan(P, L):
    """Dua baris mangkuk isap di sisi bawah lengan."""
    r = np.maximum(L[:, 4], .01)
    f = np.log(r) / .17
    d = np.full(len(P), 9, F)
    for s, g in ((-1, 0), (1, .5)):
        u = np.angle(np.exp(1j * (L[:, 3] + math.pi / 2 - s * .46)))
        v = (f + g) - np.round(f + g)
        d = np.minimum(d, np.sqrt((u * 1.05) ** 2 + (v * .17 / .24 * 1.35) ** 2) / .42)
    return d, r


def lengan(P, L):
    d, r = cawan(P, L)
    isap = r * (.20 * np.exp(-((d - .8) / .17) ** 2) - .17 * tangga(.75, .1, d))
    return np.where(d < 1.25, isap, bintil(P, L) * np.clip(r / .1, .25, 1))


def warna_kulit(P, L, N, ao, h):
    b = awan(P * 3.2 + 4)
    c = lebur(MERAH, GELAP, tangga(.36, .62, b))
    a, _ = sel(P * 9 + 7)
    c = lebur(c, rgb("#c8543f"), .55 * tangga(.42, .15, a) * tangga(.35, .6, awan(P * 2.2)))
    c = lebur(c, rgb("#16222e"), .45 * tangga(.5, .75, N[:, 2]) * tangga(.4, .7, awan(P * 7)))
    c = lebur(c, PUCAT, .5 * tangga(.1, -.75, N[:, 2]))
    kilau = tangga(.16, .02, a) * tangga(.55, .7, awan(P * 2.6 + 11))
    c = lebur(c, rgb("#57d6ff"), kilau * .9)
    return c, kilau * .85, .34 + .25 * awan(P * 20, 2)


def warna_lengan(P, L, N, ao, h):
    c, e, k = warna_kulit(P, L, N, ao, h)
    d, r = cawan(P, L)
    bawah = tangga(1.15, .55, np.abs(np.angle(np.exp(1j * (L[:, 3] + math.pi / 2)))))
    c = lebur(c, lebur(PUCAT, rgb("#a8584f"), awan(P * 12)), .85 * bawah)
    c = lebur(c, rgb("#f0cdb4"), tangga(.3, .1, np.abs(d - .82)))
    c = lebur(c, rgb("#4a1822"), tangga(.6, .2, d) * .85)
    return c, e * (1 - bawah), k


def warna_mata(P, L, N, ao, h):
    x, z = L[:, 0] / .105, L[:, 2] / .105
    r = np.sqrt(L[:, 1] ** 2 * 0 + x * x + z * z)
    y = L[:, 1] / .105
    r = np.sqrt(y * y + z * z)
    celah = tangga(.17, .09, np.abs(z + .10 * np.cos(y * 3.0) - .1)) * tangga(.68, .58, np.abs(y))
    c = lebur(rgb("#ffb52a"), rgb("#b8480e"), tangga(.3, .85, r) * (.6 + .4 * derau(np.stack([np.arctan2(z, y) * 9, r * 3, r * 0], 1))))
    c = lebur(c, rgb("#050304"), celah)
    c = lebur(c, rgb("#2a0d12"), tangga(.84, .95, r))
    return c, (1 - celah) * tangga(.95, .5, r) * .55, np.full(len(P), .12)


def kayu(P, L):
    u = L[:, 3] * np.maximum(L[:, 4], .02)
    return .007 * (gurat(np.stack([u * 60, L[:, 2] * 4, u * 0], 1)) - .5) - .006 * tangga(.6, .75, awan(P * 14))


def warna_kayu(P, L, N, ao, h):
    c = lebur(rgb("#4b3a2a"), rgb("#8a7355"), awan(np.stack([L[:, 0] * 50, L[:, 1] * 50, L[:, 2] * 5], 1)))
    return lebur(c, rgb("#3f5138"), .7 * tangga(.5, .7, awan(P * 7))), np.zeros(len(P)), np.full(len(P), .85)


def warna_layar(P, L, N, ao, h):
    c = lebur(rgb("#b9a98b"), rgb("#6d6253"), tangga(.35, .7, awan(P * 6)))
    return lebur(c, rgb("#8e2f24"), .8 * (np.abs(np.sin(P[:, 2] * 22)) > .82)), np.zeros(len(P)), np.full(len(P), .95)


p.bahan = dict(kulit=(bintil, warna_kulit), lengan=(lengan, warna_lengan), mata=(None, warna_mata), kayu=(kayu, warna_kayu), layar=(lambda P, L: .02 * (awan(P * 6) - .5), warna_layar),
               karang=(lambda P, L: .02 * (sel(P * 26)[0] - .4), lambda P, L, N, ao, h: (lebur(rgb("#6e6a5a"), rgb("#cfc6ab"), awan(P * 18)), np.zeros(len(P)), np.full(len(P), .9))))

# kepala dan mantel
p.elips((0, .02, .1), (.36, .33, .26), "kepala", "kulit", 0)
p.elips((0, .13, .52), (.44, .43, .46), "mantel", "kulit", .2)
p.elips((0, .27, .85), (.37, .37, .42), "mantel", "kulit", .25)
p.elips((0, .36, 1.12), (.2, .2, .26), "ujung", "kulit", .25)
p.rantai([(0, -.02, .42), (0, -.05, .7), (0, .0, .98), (0, .12, 1.2)], [.03, .05, .045, .02], ["mantel", "mantel", "ujung"], "kulit", .12)
for s in (-1, 1):
    for x, y, z in ((.24, -.13, .62), (.3, .0, .9), (.36, .1, .5)):
        p.elips((s * x, y, z), (.055, .055, .07), "mantel", "kulit", .08)
    # rongga mata menonjol dengan kelopak tebal
    p.elips((s * .3, -.17, .2), (.15, .15, .14), "kepala", "kulit", .09)
    p.elips((s * .385, -.255, .205), (.09, .09, .075), "kepala", "kulit", .03, kurang=True)
    p.elips((s * .35, -.215, .2), (.105, .105, .105), "kepala", "mata", 0, putar(z=s * .85 + (math.pi / 2 if s < 0 else -math.pi / 2)))
    R = poros((s * .72, -.7, .0))
    p.cincin((s * .372, -.24, .2), .098, .024, "kepala", "kulit", .02, R)
    p.rantai([(s * .27, -.345, .25), (s * .37, -.285, .31), (s * .46, -.16, .27)], [.03, .042, .03], "kepala", "kulit", .03)
    p.rantai([(s * .2, -.05, .02), (s * .4, .12, .0), (s * .47, .2, .06)], [.08, .075, .06], "kepala", "kulit", .06)
# selaput di antara pangkal lengan dan paruh
p.elips((0, 0, -.08), (.42, .40, .15), "akar", "kulit", .12)
p.elips((0, -.02, -.26), (.12, .12, .1), "akar", "kulit", .05, kurang=True)
for a, T, n in LENGAN:
    p.rantai([(0, 0, -.06)] + T, [.16, .165, .142, .118, .094, .071, .05, .031, .011], ["akar"] + n, "lengan", .07)
# tiang pinisi yang patah, layar sobek, dan tali
A, B1 = np.array((.1, .3, .8)), np.array((.5, .55, 1.75))
d = satuan(B1 - A)
p.rantai([A, B1, B1 + d * .05 + (.03, 0, .03)], [.042, .034, .008], "mantel", "kayu", .004)
m = A + (B1 - A) * .72
p.rantai([m + (-.42, .2, .05), m + (.36, -.2, -.02)], [.02, .022], "mantel", "kayu", .004)


def layar(P):
    q = (P - m) @ poros((-.42, .22, .04), (0, 0, 1)).astype(F)
    lebar = np.abs(q[:, 2] - .02) - .36
    bawah = -q[:, 1] - (.5 + .22 * (awan(np.stack([q[:, 2] * 9, q[:, 2] * 0, q[:, 2] * 0], 1), 3) - .5) * 2)
    tebal = np.abs(q[:, 0] - .06 * np.sin(q[:, 1] * 5 + 1) + .05 * np.sin(q[:, 2] * 6)) - .011
    sobek = .06 - np.abs(awan(P * 4 + 3) - .33) * 1.2
    return np.maximum(np.maximum(np.maximum(lebar, bawah), np.maximum(tebal, q[:, 1] - .02)), sobek)


p.fungsi(layar, m - .62, m + .5, "mantel", "layar", 0)
for q in ((.2, .1, .98), (-.3, .1, .75), (-.24, .33, 1.02), (.33, .32, .6), (.05, -.27, .62), (-.12, -.2, .9), (-.36, .32, .5)):
    for i in range(4):
        v = rng.normal(size=3) * .05
        p.rantai([np.array(q) + v, (np.array(q) + v) + satuan(np.array(q) + v - (0, .2, .7)) * .035], [.034, .02], "mantel", "karang", .012)


# ---------- gerak
def lambai(t, kuat, cepat=1, jalan=.75):
    r = {}
    for i, (a, T, n) in enumerate(LENGAN):
        for j in range(7):
            w = math.tau * t * cepat + i * 1.7 - j * jalan
            k = kuat * (.05 + .035 * j)
            tepi = Vector((-math.sin(a), math.cos(a), 0))
            r[n[j]] = Quaternion(tepi, k * math.sin(w)) @ Quaternion((0, 0, 1), k * .8 * math.sin(w * 1 + 1.3 + i))
    return r


def diam(t):
    w = math.tau * t
    n = math.sin(w)
    return lambai(t, 1.0) | {"geser": (0, 0, .03 * n), "kepala": (.03 * n, 0, .05 * math.sin(w + 1)), "mantel": (.05 * math.sin(w - .6), .03 * math.sin(w), 0), "ujung": (.09 * math.sin(w - 1.2), .05 * math.sin(w - .5), 0)}


def cambuk(t, siapa, r):
    """Lengan terangkat, lalu menghantam ke depan dengan gelombang dari pangkal ke ujung."""
    for i in siapa:
        a, T, n = LENGAN[i]
        tepi = Vector((-math.sin(a), math.cos(a), 0))
        for j in range(7):
            u = t - j * .022
            x = kunci(u, [(0, 0), (.34, -.30), (.44, -.34), (.56, .62), (.7, .50), (1, 0)])
            x *= (1.25, 1.05, .8, .55, .35, .2, .1)[j] if x > 0 else 1  # pangkal menghantam, ujung lurus menyabet
            s = kunci(u, [(0, 0), (.34, .05), (.56, -.05), (1, 0)]) * (1 if i < 4 else -1)
            r[n[j]] = Quaternion(tepi, x) @ Quaternion((0, 0, 1), s) @ r[n[j]]
    return r


def serang(t):
    b = kunci(t, [(0, 0), (.4, -.7), (.56, 1), (.75, .7), (1, 0)])
    return cambuk(t, (0, 7, 1, 6), lambai(t, 0)) | {"geser": (0, -.14 * b, -.04 * b), "akar": (.16 * b, 0, 0), "kepala": (.12 * b, 0, 0), "mantel": (-.22 * b, 0, 0), "ujung": (-.25 * b, 0, 0)}


def raung(t):
    a = kunci(t, [(0, 0), (.25, -.3), (.42, 1), (.78, .95), (1, 0)])
    r = lambai(t, .5 * a, 2)
    for i, (h, T, n) in enumerate(LENGAN):
        tepi = Vector((-math.sin(h), math.cos(h), 0))
        for j in range(6):
            r[n[j]] = Quaternion(tepi, -.17 * a) @ r[n[j]]
    g = .02 * a * math.sin(t * 90)
    return r | {"geser": (0, .02 * a, .10 * a), "kepala": (-.14 * a, g, 0), "mantel": (-.10 * a, g, 0), "ujung": (.25 * a, 0, 0)}


GERAK = lambda: [klip(p, "diam", 5, 12, diam), klip(p, "serang", 2.2, 20, serang), klip(p, "raung", 2.8, 16, raung)]
if __name__ == "__main__":
    if "intip" in sys.argv:
        intip(p, .0135, os.path.join(AKAR, "trailer", "intip", p.nama), [((2.0, -5.6, 1.1), (0, 0, .35)), ((1.2, -2.0, .55), (.12, 0, .3))], (760, 760))
    else:
        panggang(p, 17000, .0105, 2048, .003, .05, dekatkan((0, -.2, .2), .3, .22), GERAK())
