"""Naga ular Jawa-Bali: badan sangat panjang meliuk, sirip kecil pengganti sayap, mahkota dan surai."""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bara as b

V = b.V
b.N = [V(0, .2, 2.5), V(0, .65, 3.4), V(0, 1.35, 4.05), V(0, 2.1, 4.6), V(0, 2.65, 5.35), V(0, 2.75, 6.2)]
b.EK = b.rantai_ekor(2.15, .04, .95, 1.5)
b.PROFIL = [(-23.5, .03, .03, .03), (-21, .14, .15, .13), (-17, .34, .37, .33), (-12, .55, .58, .54), (-7, .70, .74, .72), (-4, .76, .80, .78), (-1.9, .80, .86, .86),
            (-.6, .76, .82, .84), (.8, .80, .84, .90), (1.9, .80, .86, .92), (2.7, .70, .76, .76), (3.6, .57, .62, .60), (4.8, .50, .54, .50), (5.7, .48, .50, .47), (6.45, .47, .44, .41)]
b.bentuk_sayap((.65, .35, 1.3), (1.2, .5, .8), (1.75, .55, 1.15), [(3.3, .5, .2), (3.0, .48, -.6), (2.35, .46, -1.1), (1.55, .44, -1.0)], (.6, .2, -.3), [.28, .28, .28], .32, .4, .2)
b.KAKI_D[5] = b.KAKI_B[5] = False
b.KS, b.TK, b.DURI_H, b.EKS = 1.18, .8, .8, 1.35
b.RING, b.SISI_B, b.NDURI = (72, 34), (16, 9), (44, 18)
b.MOTIF = "kawung"
b.susun()
b.pas_duduk()


def surai(R, q):
    """Lidah-lidah surai di tengkuk, pipi, dan dagu."""
    n = 9 if q else 5
    for i in range(n):
        t = i / (n - 1)
        z = 3.1 + 3.0 * t
        p = min(b.GARIS, key=lambda g: abs(g.z - z))
        r = b.profil(z)
        bb = b.bobot_badan(z)
        L = 1.0 + 1.1 * t
        for s, naik in ((1, .35), (-1, .35), (1, .95), (-1, .95)) if q else ((1, .6), (-1, .6)):
            a = p + V(r[0] * s * math.cos(naik), r[1] * math.sin(naik), 0)
            d = V(.55 * s * math.cos(naik), .8 * math.sin(naik) + .15, -1).normalized()
            b.lembar(R, [a + V(0, .18, .25), a + d * L * .6 + V(0, .22, 0), a + d * L * 1.25 + V(0, .5, 0), a + d * L * .55 + V(0, -.12, 0), a + V(0, -.22, -.1)],
                     bb, b.SAYAP, b.R_SAYAP, [(.55, .80), (.6, .86), (.65, .9), (.6, .84), (.55, .82)])


def mahkota(R, q):
    """Jamang: deret bilah emas membara di dahi dan belakang kepala, plus garuda mungkur."""
    h = b.N[5]
    bb = [("head", 1)]
    daftar = [(-70, .75), (-46, 1.0), (-23, 1.25), (0, 1.75), (23, 1.25), (46, 1.0), (70, .75)]
    for derajat, L in daftar if q else daftar[1::2] + [daftar[3]]:
        a = math.radians(derajat)
        d = V(math.sin(a), math.cos(a), 0)
        samping = V(math.cos(a), -math.sin(a), 0) * .2
        pangkal = h + V(0, .2, .25) + d * .55
        ujung = pangkal + d * L + V(0, 0, -.45 * L)
        tengah = pangkal.lerp(ujung, .45)
        b.lembar(R, [pangkal - samping, tengah - samping * 1.5, ujung, tengah + samping * 1.5, pangkal + samping], bb, uv=[(.2, .7), (.3, .85), (.5, 1), (.7, .85), (.8, .7)])
    for s in (1, -1):
        b.lembar(R, [h + V(.3 * s, .5, -.2), h + V(.5 * s, 1.5, -1.3), h + V(.15 * s, 1.0, -1.5), h + V(.1 * s, 2.1, -2.3), h + V(0, .5, -.9)], bb, uv=[(.2, .6), (.4, .9), (.5, .8), (.5, 1), (.6, .6)])


b.HIAS = [surai, mahkota]
b.buat("ular")
