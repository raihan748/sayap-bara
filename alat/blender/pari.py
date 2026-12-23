"""Pari: badan pipih menyatu dengan sayap lebar, ekor tipis panjang, sirip kepala."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bara as b

V = b.V
b.N = [V(0, .2, 2.5), V(0, .28, 3.3), V(0, .36, 4.0), V(0, .42, 4.65), V(0, .46, 5.3), V(0, .48, 6.0)]
b.EK = b.rantai_ekor(1.75, .03)
b.PROFIL = [(-19, .02, .02, .02), (-15, .06, .06, .06), (-10, .11, .11, .10), (-6, .18, .17, .16), (-4.3, .34, .24, .22), (-3, .90, .38, .34), (-1.9, 1.75, .52, .44),
            (-.6, 2.35, .66, .54), (.8, 2.50, .74, .60), (1.9, 2.15, .72, .60), (2.7, 1.50, .62, .52), (3.6, 1.00, .50, .44), (4.8, .74, .42, .36), (5.7, .66, .38, .32), (6.25, .56, .32, .28)]
b.bentuk_sayap((1.9, .25, 2.6), (4.4, .38, 2.0), (7.4, .42, 1.6), [(14.0, .2, -1.8), (10.6, .25, -2.7), (7.4, .25, -3.4), (4.4, .22, -4.3)], (.8, .05, -4.6), [.05, .06, .08], .7, .7, -.25)
b.KAKI_D[5] = b.KAKI_B[5] = False
b.KS, b.TK, b.DURI_H, b.EKS = .85, .22, .22, .3
b.MOTIF = "truntum"
b.susun()
b.pas_duduk()


def sirip(R, q):
    """Dua sirip kepala yang menggulung ke depan, seperti pari manta."""
    h = b.N[5]
    bb = [("head", 1)]
    for s in (1, -1):
        P = [(.45, .05, .2), (1.15, .1, 1.3), (1.2, .05, 2.6), (.65, -.1, 3.5), (.78, .0, 2.5), (.62, -.05, 1.3)]
        b.lembar(R, [h + V(x * s, y, z) for x, y, z in P], bb, b.SAYAP, b.R_SAYAP, [(.4, .72), (.5, .84), (.55, .9), (.6, .93), (.62, .82), (.6, .7)])


b.HIAS = [sirip]
b.buat("pari")
