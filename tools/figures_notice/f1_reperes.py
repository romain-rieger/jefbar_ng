from common import *

def P(X, Y, Z):
    # axonométrie : X à droite, Y en haut, Z vers l'observateur (en bas à gauche)
    return np.array([X - 0.42 * Z, Y - 0.55 * Z])

fig, axs = plt.subplots(1, 2, figsize=(10.5, 4.4), gridspec_kw={"width_ratios": [1.55, 1]})
ax = axs[0]
ax.set_aspect("equal"); ax.axis("off"); ax.set_xlim(-1.2, 6.2); ax.set_ylim(-1.3, 3.6)

O = P(0, 0, 0)
for v, t in (((1.3, 0, 0), "X"), ((0, 1.3, 0), "Y"), ((0, 0, 1.6), "Z")):
    q = P(*v)
    arrow(ax, O, q, color=STRUCT, lw=1.3, ms=10)
    off = {"X": (0.15, -0.05), "Y": (0, 0.15), "Z": (-0.12, -0.12)}[t]
    label(ax, q + off, t, fs=12)
label(ax, O + (-0.12, 0.12), "O", fs=12)

A3 = np.array([2.0, 0.6, 0.0]); B3 = np.array([5.6, 1.9, 0.0])
A, B = P(*A3), P(*B3)
ax.plot([A[0], B[0]], [A[1], B[1]], color="#b0bec5", lw=6, solid_capstyle="round", zorder=3)
node(ax, A, r=0.09); node(ax, B, r=0.09)
label(ax, A + (0.1, -0.35), "A (amont)", fs=10.5)
label(ax, B + (0.0, 0.3), "B (aval)", fs=10.5)

e1 = (B3 - A3) / np.linalg.norm(B3 - A3)
e2 = np.cross([0, 0, 1], e1); e2 /= np.linalg.norm(e2)
e3 = np.cross(e1, e2)
G3 = A3 + 0.5 * (B3 - A3)
G = P(*G3)
for e, c, t in ((e1, X1, "$x_1$"), (e2, X2, "$x_2$"), (e3, X3, "$x_3$")):
    q = P(*(G3 + 1.05 * e))
    arrow(ax, G, q, color=c, lw=1.8, ms=11, z=8)
    d = q - G; d = d / np.linalg.norm(d)
    label(ax, q + 0.22 * d, t, color=c, fs=13)
ax.add_patch(Circle(G, 0.06, fc="white", ec=STRUCT, zorder=9))
label(ax, G + (0.25, -0.18), "G", fs=10)
ax.text(-1.1, 3.35, "Repère global OXYZ (OY vertical ascendant)\nRepère local de la poutre AB, ψ = 0",
        fontsize=10, va="top", color="#444")

# --- vue en bout de la section : rôle de ψ
ax = axs[1]
ax.set_aspect("equal"); ax.axis("off"); ax.set_xlim(-2.0, 2.0); ax.set_ylim(-2.0, 2.2)
psi = np.radians(25)
c, s = np.cos(psi), np.sin(psi)
R = np.array([[c, -s], [s, c]])
rect = np.array([[-0.35, -0.9], [0.35, -0.9], [0.35, 0.9], [-0.35, 0.9]])
ax.add_patch(Polygon(rect @ R.T, closed=True, fc="#eceff1", ec=STRUCT, lw=1.4))
# x2^0 vertical (dans le plan de la vue), x3^0 horizontal
arrow(ax, (0, 0), (0, 1.55), color=GREY, lw=1.2, ms=9, ls="--")
arrow(ax, (0, 0), (-1.55, 0), color=GREY, lw=1.2, ms=9, ls="--")
label(ax, (0.28, 1.6), "$x_2^0$", color=GREY, fs=12)
label(ax, (-1.6, 0.2), "$x_3^0$", color=GREY, fs=12)
x2 = R @ np.array([0, 1.6]); x3 = R @ np.array([-1.6, 0])
arrow(ax, (0, 0), x2, color=X2, lw=1.8, ms=11)
arrow(ax, (0, 0), x3, color=X3, lw=1.8, ms=11)
label(ax, x2 + (-0.12, 0.2), "$x_2$", color=X2, fs=13)
label(ax, x3 + (-0.05, -0.22), "$x_3$", color=X3, fs=13)
t = np.linspace(np.pi / 2, np.pi / 2 + psi, 30)
ax.plot(1.05 * np.cos(t), 1.05 * np.sin(t), color=STRUCT, lw=1)
label(ax, (-0.32, 1.22), "ψ", fs=13)
ax.add_patch(Circle((0, 0), 0.11, fc="white", ec=X1, lw=1.4, zorder=6))
ax.add_patch(Circle((0, 0), 0.03, fc=X1, ec=X1, zorder=7))
label(ax, (0.42, -0.2), "$x_1$", color=X1, fs=13)
ax.text(0, -1.55, "Section vue de l'aval ($x_1$ vers l'observateur)\n"
        "$x_2$, $x_3$ : axes principaux d'inertie", ha="center", va="top", fontsize=10, color="#444")
fig.tight_layout()
save(fig, "fig_reperes")
