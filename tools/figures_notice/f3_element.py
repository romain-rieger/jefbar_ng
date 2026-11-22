from common import *

def herm(xi, h, v1, t1, v2, t2):
    return v1 * (1 - 3 * xi**2 + 2 * xi**3) + t1 * h * (xi - 2 * xi**2 + xi**3) + v2 * (3 * xi**2 - 2 * xi**3) \
        + t2 * h * (-xi**2 + xi**3)

def angle_mark(ax, p, slope, r, side, label_txt, color=DISP):
    """Arc entre l'horizontale et la tangente de pente `slope` au point p (side = +1 vers la droite)."""
    a = np.arctan(slope)
    if side > 0:
        t = np.linspace(0, a, 30)
        ax.plot([p[0], p[0] + 1.25 * r], [p[1], p[1]], color=GREY, lw=0.9, ls="--")
    else:
        t = np.linspace(np.pi, np.pi + a, 30)
        ax.plot([p[0], p[0] - 1.25 * r], [p[1], p[1]], color=GREY, lw=0.9, ls="--")
    x = p[0] + r * np.cos(t); y = p[1] + r * np.sin(t)
    if side > 0:
        ax.plot(x[:-2], y[:-2], color=color, lw=1.3)
        arrow(ax, (x[-3], y[-3]), (x[-1], y[-1]), color=color, lw=1.3, ms=8)
    else:
        ax.plot(x[:-2], y[:-2], color=color, lw=1.3)
        arrow(ax, (x[-3], y[-3]), (x[-1], y[-1]), color=color, lw=1.3, ms=8)
    m = len(t) // 2
    ax.text(p[0] + 1.45 * r * np.cos(t[m]) * (1 if side > 0 else 1), p[1] + 1.45 * r * np.sin(t[m]),
            label_txt, color=color, fontsize=12, ha="center", va="center")


fig = plt.figure(figsize=(11, 6.6))
gs = fig.add_gridspec(2, 4, height_ratios=[1.35, 1], hspace=0.05, wspace=0.15)

# ---------------- haut : l'élément et ses 4 ddl
ax = fig.add_subplot(gs[0, :])
ax.set_aspect("equal"); ax.axis("off"); ax.set_xlim(-1.6, 9.2); ax.set_ylim(-1.5, 2.6)
h = 6.0
vA, tA, vB, tB = 0.55, 0.32, 1.55, 0.26
xi = np.linspace(0, 1, 200)
ax.plot([0, h], [0, 0], color="#b0bec5", lw=5, solid_capstyle="round", zorder=1)
ax.plot(xi * h, herm(xi, h, vA, tA, vB, tB), color=DISP, lw=2.2, zorder=3)
node(ax, (0, 0), color="#78909c"); node(ax, (h, 0), color="#78909c")
node(ax, (0, vA), color=DISP); node(ax, (h, vB), color=DISP)
label(ax, (0, -0.35), "A", fs=12); label(ax, (h, -0.35), "B", fs=12)
label(ax, (h / 2, -0.4), "position initiale", fs=9.5, color="#78909c")
label(ax, (h / 2 + 0.3, 1.75), "déformée : $v(s) = N_1 u_{2A} + N_2\\,\\theta_{3A} + N_3 u_{2B} + N_4\\,\\theta_{3B}$",
      fs=10.5, color=DISP)
# translations
arrow(ax, (-0.45, 0), (-0.45, vA), color=DISP, lw=1.5, ms=10)
ax.plot([-0.6, 0], [0, 0], color=GREY, lw=0.8); ax.plot([-0.6, 0], [vA, vA], color=GREY, lw=0.8, ls=":")
label(ax, (-0.95, vA / 2), "$u_{2A}$", color=DISP, fs=12)
arrow(ax, (h + 0.45, 0), (h + 0.45, vB), color=DISP, lw=1.5, ms=10)
ax.plot([h, h + 0.6], [0, 0], color=GREY, lw=0.8); ax.plot([h, h + 0.6], [vB, vB], color=GREY, lw=0.8, ls=":")
label(ax, (h + 0.95, vB / 2), "$u_{2B}$", color=DISP, fs=12)
# rotations = pentes des tangentes
angle_mark(ax, (0, vA), tA, 1.6, +1, "")
label(ax, (2.05, vA + 0.28), "$\\theta_{3A}$", color=DISP, fs=12)
angle_mark(ax, (h, vB), tB, 1.6, -1, "")
label(ax, (h - 1.25, vB - 0.6), "$\\theta_{3B}$", color=DISP, fs=12)
for p, sl in (((0, vA), tA), ((h, vB), tB)):
    d = np.array([1, sl]) / np.hypot(1, sl)
    q0 = np.array(p) - 0.9 * d; q1 = np.array(p) + 0.9 * d
    ax.plot([q0[0], q1[0]], [q0[1], q1[1]], color=DISP, lw=1, ls="--")
# repère
o = np.array([7.9, -1.2])
arrow(ax, o, o + (0.8, 0), color=X1, lw=1.3, ms=9); label(ax, o + (1.05, 0), "$x_1$", color=X1)
arrow(ax, o, o + (0, 0.7), color=X2, lw=1.3, ms=9); label(ax, o + (0, 0.9), "$x_2$", color=X2)
ax.text(-1.55, 2.55, "Élément de flexion dans le plan $(x_1, x_2)$, longueur $h$ : 4 ddl.\n"
        "$u_{2A}, u_{2B}$ : translations selon $x_2$.   $\\theta_{3A}, \\theta_{3B}$ : rotations des sections "
        "= pentes de la déformée ($\\theta_3 = v'$), positives de $x_1$ vers $x_2$.",
        fontsize=9.5, va="top", color="#444")

# ---------------- bas : les 4 fonctions de forme, dessinées comme des déformées
cases = [
    ("$N_1 = 1 - 3\\xi^2 + 2\\xi^3$", "$u_{2A} = 1$", (1, 0, 0, 0)),
    ("$N_2 = h\\,(\\xi - 2\\xi^2 + \\xi^3)$", "$\\theta_{3A} = 1$", (0, 1, 0, 0)),
    ("$N_3 = 3\\xi^2 - 2\\xi^3$", "$u_{2B} = 1$", (0, 0, 1, 0)),
    ("$N_4 = h\\,(-\\xi^2 + \\xi^3)$", "$\\theta_{3B} = 1$", (0, 0, 0, 1)),
]
for k, (form, dof, (a1, b1, a2, b2)) in enumerate(cases):
    ax = fig.add_subplot(gs[1, k])
    ax.set_aspect("equal"); ax.axis("off"); ax.set_xlim(-0.6, 4.6); ax.set_ylim(-1.7, 1.9)
    hh = 4.0
    sc = 1.2      # amplitude dessinée d'une translation unité
    st = 0.75     # pente dessinée d'une rotation unité
    y = herm(xi, hh, sc * a1, st * b1, sc * a2, st * b2)
    ax.plot([0, hh], [0, 0], color="#b0bec5", lw=4, solid_capstyle="round")
    ax.plot(xi * hh, y, color=DISP, lw=2)
    node(ax, (0, 0), color="#78909c", r=0.06); node(ax, (hh, 0), color="#78909c", r=0.06)
    if a1:
        arrow(ax, (-0.3, 0), (-0.3, sc), color=LOAD, lw=1.4, ms=9)
    if a2:
        arrow(ax, (hh + 0.3, 0), (hh + 0.3, sc), color=LOAD, lw=1.4, ms=9)
    if b1:
        ax.plot([0, 1.1], [0, 1.1 * st], color=LOAD, lw=1.2, ls="--")
    if b2:
        ax.plot([hh, hh - 1.1], [0, -1.1 * st], color=LOAD, lw=1.2, ls="--")
    ax.text(hh / 2, 1.75, dof + ", autres ddl nuls", ha="center", fontsize=10, color=LOAD)
    ax.text(hh / 2, -1.25, form, ha="center", fontsize=10.5, color=DISP)
    ax.text(hh / 2, -1.68, "$\\xi = s/h$", ha="center", fontsize=9, color="#666")
fig.text(0.5, 0.425, "Les quatre fonctions de forme cubiques d'Hermite : chacune est la déformée obtenue en imposant "
         "un ddl égal à 1 et les trois autres nuls (en rouge : le ddl imposé)", ha="center", fontsize=10, color="#444")
save(fig, "fig_element_hermite")
