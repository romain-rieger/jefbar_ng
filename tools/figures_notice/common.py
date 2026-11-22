"""Outils de dessin communs aux figures de la notice JEFBAR NG.

Régénérer toutes les figures : cd tools/figures_notice && for f in f*.py; do python3 $f; done
(dépendances : numpy, matplotlib, scipy)."""
import os
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyArrowPatch, Polygon, Circle, Arc

plt.rcParams.update({
    "font.family": "DejaVu Sans",
    "font.size": 11,
    "mathtext.fontset": "dejavusans",
    "svg.fonttype": "path",
    "axes.linewidth": 0.8,
})

STRUCT = "#2b2b2b"
LOAD = "#c62828"
DISP = "#1565c0"
X1 = "#d32f2f"
X2 = "#2e7d32"
X3 = "#1565c0"
GREY = "#9e9e9e"
POS = "#1976d2"   # valeurs positives (comme dans le logiciel)
NEG = "#ef6c00"   # valeurs négatives


def new(w, h, xlim, ylim):
    fig, ax = plt.subplots(figsize=(w, h))
    ax.set_xlim(*xlim)
    ax.set_ylim(*ylim)
    ax.set_aspect("equal")
    ax.axis("off")
    return fig, ax


ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
OUT = os.path.join(ROOT, "docs", "figures")                       # SVG de la notice
OUT_GUI = os.path.join(ROOT, "crates", "jefbar-gui", "assets", "figures")  # PNG de la page Théorie


def save(fig, name):
    os.makedirs(OUT, exist_ok=True)
    os.makedirs(OUT_GUI, exist_ok=True)
    fig.savefig(os.path.join(OUT, f"{name}.svg"), bbox_inches="tight", pad_inches=0.05, facecolor="white")
    fig.savefig(os.path.join(OUT_GUI, f"{name}.png"), bbox_inches="tight", pad_inches=0.05, facecolor="white", dpi=120)
    plt.close(fig)


def arrow(ax, p, q, color=LOAD, lw=1.6, ms=12, style="-|>", z=5, ls="-"):
    ax.add_patch(FancyArrowPatch(p, q, arrowstyle=style, mutation_scale=ms, color=color, lw=lw,
                                 shrinkA=0, shrinkB=0, zorder=z, linestyle=ls))


def moment(ax, c, r, ccw=True, color=LOAD, lw=1.6, a0=40, a1=320, ms=11):
    """Flèche courbe de moment autour de c ; ccw = sens trigonométrique."""
    t = np.radians(np.linspace(a0, a1, 60))
    x = c[0] + r * np.cos(t)
    y = c[1] + r * np.sin(t)
    if not ccw:
        x, y = x[::-1], y[::-1]
    ax.plot(x[:-3], y[:-3], color=color, lw=lw, zorder=5, solid_capstyle="round")
    arrow(ax, (x[-4], y[-4]), (x[-1], y[-1]), color=color, lw=lw, ms=ms)


def fixed(ax, p, direction="left", size=0.5, color=STRUCT):
    """Encastrement : mur hachuré ; direction = côté du mur par rapport au point."""
    x, y = p
    if direction in ("left", "right"):
        s = -1 if direction == "left" else 1
        ax.plot([x, x], [y - size, y + size], color=color, lw=2.2, zorder=4)
        for k in np.linspace(-size, size, 7):
            ax.plot([x, x + s * 0.18], [y + k, y + k - 0.18], color=color, lw=0.9)
    else:
        s = -1 if direction == "down" else 1
        ax.plot([x - size, x + size], [y, y], color=color, lw=2.2, zorder=4)
        for k in np.linspace(-size, size, 7):
            ax.plot([x + k, x + k - 0.18], [y, y + s * 0.18], color=color, lw=0.9)


def pin(ax, p, size=0.28, rot=0, roller=False, color=STRUCT):
    """Appui articulé (triangle + rotule), rot en degrés (0 = appui dessous)."""
    c, s = np.cos(np.radians(rot)), np.sin(np.radians(rot))
    R = np.array([[c, -s], [s, c]])
    pts = np.array([[0, 0], [-size, -1.6 * size], [size, -1.6 * size]]) @ R.T + p
    ax.add_patch(Polygon(pts, closed=True, fc="white", ec=color, lw=1.4, zorder=3))
    ax.add_patch(Circle(p, 0.07, fc="white", ec=color, lw=1.4, zorder=6))
    base = np.array([[-1.5 * size, -1.6 * size], [1.5 * size, -1.6 * size]])
    if roller:
        for xx in (-0.6 * size, 0, 0.6 * size):
            cc = np.array([xx, -1.6 * size - 0.07]) @ R.T + p
            ax.add_patch(Circle(cc, 0.06, fc="white", ec=color, lw=1.0, zorder=3))
        base = base + np.array([0, -0.14])
    b = base @ R.T + p
    ax.plot(b[:, 0], b[:, 1], color=color, lw=1.4)
    for xx in np.linspace(-1.4 * size, 1.4 * size, 6):
        q0 = np.array([xx, base[0, 1]]) @ R.T + p
        q1 = np.array([xx - 0.12, base[0, 1] - 0.12]) @ R.T + p
        ax.plot([q0[0], q1[0]], [q0[1], q1[1]], color=color, lw=0.8)


def node(ax, p, color=STRUCT, r=0.07):
    ax.add_patch(Circle(p, r, fc=color, ec=color, zorder=7))


def dim(ax, p, q, text, off=(0, -0.5), color="#555555", fs=10):
    p = np.array(p) + off
    q = np.array(q) + off
    arrow(ax, p, q, color=color, lw=0.8, ms=8, style="<|-|>")
    m = (p + q) / 2
    ax.text(m[0], m[1] - 0.08, text, ha="center", va="top", color=color, fontsize=fs)


def label(ax, p, t, color=STRUCT, fs=11, **kw):
    kw.setdefault("ha", "center")
    kw.setdefault("va", "center")
    ax.text(p[0], p[1], t, color=color, fontsize=fs, **kw)
