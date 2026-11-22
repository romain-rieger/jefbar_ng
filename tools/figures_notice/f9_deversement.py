from common import *

fig = plt.figure(figsize=(11, 4.6))
# ---------- (a) élévation et vue de dessus
ax = fig.add_axes([0.0, 0.05, 0.6, 0.9])
ax.set_aspect("equal"); ax.axis("off"); ax.set_xlim(-1.6, 9.3); ax.set_ylim(-4.6, 2.4)
L = 8.0
# élévation : lame de hauteur h dans le plan (x1, x2)
ax.add_patch(Polygon([[0, -0.35], [L, -0.35], [L, 0.35], [0, 0.35]], fc="#eceff1", ec=STRUCT, lw=1.3))
moment(ax, (0, 0), 0.75, ccw=False, color=LOAD, a0=110, a1=250)
moment(ax, (L, 0), 0.75, ccw=True, color=LOAD, a0=-70, a1=70)
label(ax, (-0.95, 0.85), "M", color=LOAD, fs=12); label(ax, (L + 0.95, 0.85), "M", color=LOAD, fs=12)
label(ax, (L / 2, 0.8), "élévation : plan de chargement $(x_1, x_2)$, $M_{f3} = M$ uniforme", fs=10, color="#444")
arrow(ax, (-1.1, -1.25), (-0.3, -1.25), color=X1, lw=1.3, ms=9); label(ax, (-0.05, -1.25), "$x_1$", color=X1, fs=11)
arrow(ax, (-1.1, -1.25), (-1.1, -0.6), color=X2, lw=1.3, ms=9); label(ax, (-1.1, -0.4), "$x_2$", color=X2, fs=11)
# vue de dessus : flexion latérale u3 (extrémités bloquées : 1 − cos)
y0 = -3.0
x = np.linspace(0, L, 200)
u3 = 0.8 * 0.5 * (1 - np.cos(2 * np.pi * x / L))
ax.plot([0, L], [y0, y0], color=GREY, lw=1, ls="--")
ax.plot(x, y0 - u3, color=STRUCT, lw=3)
# nervures : rotation de torsion (proportionnelle à u3 ici)
for xx in np.linspace(0.8, L - 0.8, 8):
    uu = 0.8 * 0.5 * (1 - np.cos(2 * np.pi * xx / L))
    ax.plot([xx, xx], [y0 - uu - 0.7 * uu, y0 - uu + 0.7 * uu], color=DISP, lw=1.6)
arrow(ax, (L / 2 + 0.55, y0), (L / 2 + 0.55, y0 - 0.74), color=DISP, lw=1.2, ms=9, style="<|-|>")
label(ax, (L / 2 + 0.95, y0 - 0.2), "$u_3$", color=DISP, fs=12)
label(ax, (L / 2, y0 - 1.45), "vue de dessus : flexion latérale $u_3$ ; traits bleus : emprise $h\\,\\sin\\theta_1$ de la section tournée", fs=10, color="#444")
o = np.array([-1.45, y0 + 0.75])
arrow(ax, o, o + (0.65, 0), color=X1, lw=1.3, ms=9); label(ax, o + (0.85, 0.15), "$x_1$", color=X1, fs=11)
arrow(ax, o, o + (0, -0.6), color=X3, lw=1.3, ms=9); label(ax, o + (-0.25, -0.6), "$x_3$", color=X3, fs=11)
ax.add_patch(Circle(o, 0.08, fc="white", ec=X2, lw=1.2, zorder=6)); ax.add_patch(Circle(o, 0.025, fc=X2, zorder=7))
label(ax, o + (-0.3, 0.15), "$x_2$", color=X2, fs=11)
for xx in (0, L):
    fixed(ax, (xx, y0), "left" if xx == 0 else "right", size=0.45)

# ---------- (b) section tournée
ax = fig.add_axes([0.62, 0.05, 0.38, 0.9])
ax.set_aspect("equal"); ax.axis("off"); ax.set_xlim(-2.4, 2.0); ax.set_ylim(-2.3, 2.3)
th = np.radians(22)
c, s = np.cos(th), np.sin(th)
R = np.array([[c, -s], [s, c]])
rect = np.array([[-0.1, -1.1], [0.1, -1.1], [0.1, 1.1], [-0.1, 1.1]])
ax.add_patch(Polygon(rect, closed=True, fc="none", ec=GREY, lw=1, ls="--"))
ax.add_patch(Polygon(rect @ R.T, closed=True, fc="#eceff1", ec=STRUCT, lw=1.4))
arrow(ax, (0, 0), (0, 1.75), color=GREY, lw=1, ms=8, ls="--"); label(ax, (0.25, 1.75), "$x_2$", color=GREY)
x2p = R @ np.array([0, 1.75]); x3p = R @ np.array([-1.75, 0])
arrow(ax, (0, 0), x2p, color=X2, lw=1.5, ms=10); label(ax, x2p + (-0.2, 0.15), "$x_2'$", color=X2, fs=12)
arrow(ax, (0, 0), x3p, color=X3, lw=1.5, ms=10); label(ax, x3p + (0.0, -0.25), "$x_3'$", color=X3, fs=12)
t = np.linspace(np.pi / 2, np.pi / 2 + th, 20)
ax.plot(1.3 * np.cos(t), 1.3 * np.sin(t), color=STRUCT, lw=1); label(ax, (-0.28, 1.5), "$\\theta_1$", fs=12)
# moment M f3 selon x3 (horizontal, vers la gauche) : double flèche
arrow(ax, (0, 0), (-2.1, 0), color=LOAD, lw=1.8, ms=11)
arrow(ax, (0, 0), (-1.8, 0), color=LOAD, lw=1.8, ms=11)
label(ax, (-2.1, 0.25), "$M_{f3}\\,x_3$", color=LOAD, fs=11)
# composante sur x2'
p2 = (np.dot(np.array([-2.1, 0]), R @ np.array([0, 1]))) * (R @ np.array([0, 1]))
ax.plot([-2.1, p2[0]], [0, p2[1]], color=LOAD, lw=0.8, ls=":")
arrow(ax, (0, 0), p2, color=LOAD, lw=1.4, ms=9, ls="--")
label(ax, p2 + (0.55, 0.05), "$M_{f3}\\,\\theta_1$", color=LOAD, fs=11)
ax.add_patch(Circle((0, 0), 0.08, fc="white", ec=X1, lw=1.3, zorder=6)); ax.add_patch(Circle((0, 0), 0.025, fc=X1, zorder=7))
ax.text(-0.2, -1.65, "section tournée de $\\theta_1$ (vue de l'aval) :\nla composante $M_{f3}\\,\\theta_1$ sur $x_2'$ "
        "fléchit la lame\ndans son plan faible → $EJ_3\\,u_3'' + M_{f3}\\,\\theta_1 = 0$",
        ha="center", va="top", fontsize=9.5, color="#444")
save(fig, "fig_deversement")
