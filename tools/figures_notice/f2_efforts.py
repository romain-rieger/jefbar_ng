from common import *

fig, axs = plt.subplots(1, 3, figsize=(13, 3.9), gridspec_kw={"width_ratios": [1.9, 1, 1]})
ax = axs[0]
ax.set_aspect("equal"); ax.axis("off"); ax.set_xlim(-0.4, 9.2); ax.set_ylim(-1.9, 2.3)
h = 0.45
# partie amont
ax.add_patch(Polygon([[0, -h / 2], [3.2, -h / 2], [3.2, h / 2], [0, h / 2]], fc="#eceff1", ec=STRUCT, lw=1.3))
# partie aval
ax.add_patch(Polygon([[5.8, -h / 2], [8.6, -h / 2], [8.6, h / 2], [5.8, h / 2]], fc="#eceff1", ec=STRUCT, lw=1.3))
node(ax, (0, 0)); label(ax, (0, -0.55), "A", fs=11)
node(ax, (8.6, 0)); label(ax, (8.6, -0.55), "B", fs=11)
label(ax, (1.6, 0.6), "amont  (s' < s)", fs=10, color="#555")
label(ax, (7.3, 0.6), "aval  (s' > s)", fs=10, color="#555")
# efforts sur l'amont (action de l'aval)
G1 = np.array([3.2, 0.0])
arrow(ax, G1, G1 + (1.0, 0), color=LOAD)
label(ax, G1 + (1.15, -0.22), "N", color=LOAD, fs=12)
arrow(ax, G1, G1 + (0, 1.05), color=LOAD)
label(ax, G1 + (0.28, 1.05), "$T_2$", color=LOAD, fs=12)
moment(ax, G1, 0.62, ccw=True, color=LOAD, a0=-70, a1=230)
label(ax, G1 + (-0.5, -0.92), "$M_{f3}$", color=LOAD, fs=12)
# efforts sur l'aval (action de l'amont) : opposés
G2 = np.array([5.8, 0.0])
arrow(ax, G2, G2 + (-1.0, 0), color=GREY)
arrow(ax, G2, G2 + (0, -1.05), color=GREY)
moment(ax, G2, 0.62, ccw=False, color=GREY, a0=-50, a1=250)
label(ax, G2 + (1.5, -0.95), "efforts opposés\n(action amont → aval)", color=GREY, fs=9)
# triade
o = np.array([0.2, 1.35])
arrow(ax, o, o + (0.8, 0), color=X1, lw=1.4, ms=9); label(ax, o + (1.0, 0.0), "$x_1$", color=X1)
arrow(ax, o, o + (0, 0.7), color=X2, lw=1.4, ms=9); label(ax, o + (0, 0.88), "$x_2$", color=X2)
ax.add_patch(Circle(o, 0.08, fc="white", ec=X3, lw=1.3, zorder=6)); ax.add_patch(Circle(o, 0.025, fc=X3, zorder=7))
label(ax, o + (-0.3, -0.05), "$x_3$", color=X3)
ax.text(4.3, -1.85, "Sens positifs dans le plan $(x_1, x_2)$ : N > 0 en traction, $M_{f3} = EJ_2\\,u_2''$ > 0 "
        "fibres inférieures tendues", ha="center", fontsize=9.5, color="#444")

# --- vues 3D de la facette de l'amont : résultante puis moment
def P(a, b, c):
    # x1 vers la droite et vers l'observateur, x2 vers le haut, x3 vers la gauche et vers l'observateur
    X = 0.85 * a - 0.5 * c; Y = b; Z = 0.5 * a + 0.85 * c
    return np.array([X - 0.35 * Z, Y - 0.3 * Z])

def facet(ax, kind):
    ax.set_aspect("equal"); ax.axis("off"); ax.set_xlim(-2.4, 2.2); ax.set_ylim(-2.1, 2.3)
    L0, hh, bb = -1.8, 0.75, 0.45
    def poly(pts, fc, lw=1.0):
        ax.add_patch(Polygon([P(*p) for p in pts], fc=fc, ec=STRUCT, lw=lw))
    poly([(L0, hh, -bb), (0, hh, -bb), (0, hh, bb), (L0, hh, bb)], "#b0bec5")      # dessus
    poly([(L0, -hh, bb), (0, -hh, bb), (0, hh, bb), (L0, hh, bb)], "#cfd8dc")       # côté x3+
    poly([(0, -hh, -bb), (0, hh, -bb), (0, hh, bb), (0, -hh, bb)], "#fff3e0", 1.4)  # facette coupée
    G = P(0, 0, 0)
    col = LOAD if kind == "R" else DISP
    names = ("N", "$T_2$", "$T_3$") if kind == "R" else ("$M_t$", "$M_{f2}$", "$M_{f3}$")
    vecs = ((1.6, 0, 0), (0, 1.5, 0), (0, 0, 1.9))
    for v, t in zip(vecs, names):
        q = P(*v)
        arrow(ax, G, q, color=col, lw=1.8, ms=12)
        if kind == "M":
            arrow(ax, G, P(*(0.82 * np.array(v))), color=col, lw=1.8, ms=12)
        d = (q - G) / np.linalg.norm(q - G)
        label(ax, q + 0.3 * d, t, color=col, fs=12)
    for v, t, c in zip(vecs, ("$x_1$", "$x_2$", "$x_3$"), (X1, X2, X3)):
        q = P(*(np.array(v) * 1.0))
    ax.add_patch(Circle(G, 0.05, fc="white", ec=STRUCT, zorder=9))
    ttl = "résultante $\\mathbf{R}$" if kind == "R" else \
          "moment $\\mathbf{M}_G$ (doubles flèches)"
    ax.text(0, -1.95, ttl, ha="center", fontsize=9.5, color="#444")

facet(axs[1], "R")
facet(axs[2], "M")
fig.tight_layout()
save(fig, "fig_efforts_interieurs")
