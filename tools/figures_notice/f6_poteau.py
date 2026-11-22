from common import *

fig, axs = plt.subplots(1, 2, figsize=(10, 6.0), gridspec_kw={"width_ratios": [1, 1.25]})
# ---------- (a) poteau articulé–articulé déformé
ax = axs[0]
ax.set_aspect("equal"); ax.axis("off"); ax.set_xlim(-2.6, 2.0); ax.set_ylim(-1.3, 6.4)
L = 5.0
x = np.linspace(0, L, 100)
v = 0.9 * np.sin(np.pi * x / L)
ax.plot([0, 0], [0, L], color=GREY, lw=1, ls="--")
ax.plot(-v, x, color=STRUCT, lw=3)          # y vers la gauche : v > 0 dessiné à gauche
pin(ax, (0, 0))
# appui glissant vertical en tête : guidage horizontal bloqué
ax.add_patch(Circle((0, L), 0.07, fc="white", ec=STRUCT, lw=1.4, zorder=6))
for s in (-1, 1):
    ax.plot([s * 0.32, s * 0.32], [L - 0.45, L + 0.45], color=STRUCT, lw=1.6)
    for k in np.linspace(L - 0.4, L + 0.4, 5):
        ax.plot([s * 0.32, s * 0.47], [k, k + 0.12], color=STRUCT, lw=0.8)
    ax.add_patch(Circle((s * 0.2, L), 0.1, fc="white", ec=STRUCT, lw=1.0))
arrow(ax, (0, L + 1.25), (0, L + 0.12), color=LOAD, lw=2)
label(ax, (0.3, L + 1.0), "P", color=LOAD, fs=13)
# repère
o = np.array([1.5, 0.6])
arrow(ax, o, o + (0, 1.0), color=STRUCT, lw=1.2, ms=9); label(ax, o + (0.25, 1.0), "x", fs=12)
arrow(ax, o, o + (-0.9, 0), color=STRUCT, lw=1.2, ms=9); label(ax, o + (-0.9, -0.25), "y", fs=12)
ax.add_patch(Circle(o, 0.07, fc="white", ec=STRUCT, lw=1.1, zorder=6)); ax.add_patch(Circle(o, 0.02, fc=STRUCT, zorder=7))
label(ax, o + (0.25, -0.25), "z", fs=11)
# v(x)
xa = 3.2
va = 0.9 * np.sin(np.pi * xa / L)
arrow(ax, (0, xa), (-va, xa), color=DISP, lw=1.3, ms=9, style="<|-|>")
label(ax, (-va / 2, xa + 0.25), "v(x)", color=DISP, fs=11)
# tronçon repéré
for xx in (1.6, 2.0):
    vv = 0.9 * np.sin(np.pi * xx / L)
    ax.plot([-vv - 0.25, -vv + 0.25], [xx, xx], color=LOAD, lw=1.2)
label(ax, (-1.4, 1.8), "dx", color=LOAD, fs=11)
label(ax, (0.0, -1.15), "(a) poteau comprimé, configuration déformée", fs=10, color="#444")

# ---------- (b) tronçon dx sur la configuration déformée
ax = axs[1]
ax.set_aspect("equal"); ax.axis("off"); ax.set_xlim(-3.4, 3.4); ax.set_ylim(-3.3, 3.5)
O1 = np.array([0.5, -1.2]); O2 = np.array([-0.5, 1.4])     # dv > 0 : vers la gauche (y)
d = O2 - O1; t = d / np.linalg.norm(d); n = np.array([-t[1], t[0]])
w = 0.35
poly = [O1 - w * np.array([1, 0]), O1 + w * np.array([1, 0]), O2 + w * np.array([1, 0]), O2 - w * np.array([1, 0])]
ax.add_patch(Polygon(poly, closed=True, fc="#eceff1", ec=STRUCT, lw=1.3))
ax.plot(*zip(O1, O2), color=STRUCT, lw=1, ls=":")
node(ax, O1, r=0.06); node(ax, O2, r=0.06)
label(ax, O1 + (-0.85, 0.4), "$O_1$ (x)", fs=10, ha="right")
label(ax, O2 + (0.75, -0.3), "$O_2$ (x + dx)", fs=10, ha="left")
# face haute : action de la partie supérieure
arrow(ax, O2 + (0, 1.2), O2 + (0, 0.05), color=LOAD, lw=1.8)
label(ax, O2 + (0.3, 1.1), "P", color=LOAD, fs=12)
arrow(ax, O2, O2 + (-1.3, 0), color=LOAD, lw=1.8)
label(ax, O2 + (-1.65, 0.25), "V + dV", color=LOAD, fs=11)
moment(ax, O2, 0.6, ccw=True, color=LOAD, a0=-40, a1=200)
label(ax, O2 + (0.95, 0.75), "M + dM", color=LOAD, fs=11)
# face basse : action de la partie inférieure (opposée)
arrow(ax, O1 + (0, -1.1), O1 + (0, -0.05), color=LOAD, lw=1.8)
label(ax, O1 + (0.3, -1.0), "P", color=LOAD, fs=12)
arrow(ax, O1, O1 + (1.3, 0), color=LOAD, lw=1.8)
label(ax, O1 + (1.55, -0.25), "V", color=LOAD, fs=11)
moment(ax, O1, 0.6, ccw=False, color=LOAD, a0=140, a1=380)
label(ax, O1 + (-0.95, -0.5), "M", color=LOAD, fs=11)
# inertie
arrow(ax, (O1 + O2) / 2 + (-0.45, 0), (O1 + O2) / 2 + (-1.35, 0), color=DISP, lw=1.4, ms=10, ls="--")
label(ax, (O1 + O2) / 2 + (-2.05, -0.3), "$\\rho S\\,dx\\,\\ddot v$\n(inertie)", color=DISP, fs=11)
# cotes dx, dv
ax.plot([1.6, 1.6], [O1[1], O2[1]], color="#555", lw=0.8)
label(ax, (1.85, 0.1), "dx", color="#555", fs=10)
ax.plot([O2[0], O1[0]], [-2.65, -2.65], color="#555", lw=0.8)
ax.plot([O2[0], O2[0]], [-2.75, -2.55], color="#555", lw=0.8); ax.plot([O1[0], O1[0]], [-2.75, -2.55], color="#555", lw=0.8)
label(ax, (0, -2.9), "dv", color="#555", fs=10)
label(ax, (0, -3.25), "(b) tronçon [x, x + dx] : P vertical (direction fixe), V horizontal", fs=10, color="#444")
fig.tight_layout()
save(fig, "fig_poteau_deforme")
