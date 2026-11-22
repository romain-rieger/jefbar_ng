from common import *

# ---------- schéma de l'exemple
fig, ax = new(10, 3.6, (-1.0, 10.0), (-1.6, 2.2))
A, B, C = np.array([0.0, 0]), np.array([4.0, 0]), np.array([8.0, 0])
ax.plot([0, 8], [0, 0], color=STRUCT, lw=3, zorder=3)
fixed(ax, A, "left", size=0.6)
pin(ax, C, roller=True)
for P0, t in ((A, "A"), (B, "B"), (C, "C")):
    node(ax, P0, r=0.09)
# ddl libres : flèches et arcs centrés sur les nœuds (superposés si besoin),
# noms des points décalés pour rester lisibles
arrow(ax, B + (0, 1.6), B + (0, 0.1), color=LOAD, lw=2)
label(ax, B + (-0.3, 1.45), "F", color=LOAD, fs=13)
arrow(ax, B, B + (0, 0.85), color=DISP, lw=1.8, ms=11, z=7)
label(ax, B + (0.75, 0.8), "$q_1 = v_B$", color=DISP, fs=11)
moment(ax, B, 0.45, ccw=True, color=DISP, a0=200, a1=340)
label(ax, B + (1.0, -0.6), "$q_2 = \\theta_B$", color=DISP, fs=11)
moment(ax, C, 0.45, ccw=True, color=DISP, a0=-35, a1=80)
label(ax, C + (1.15, 0.55), "$q_3 = \\theta_C$", color=DISP, fs=11)
label(ax, A + (0.3, 0.4), "A", fs=13)
label(ax, B + (-0.75, -0.35), "B", fs=13)
label(ax, C + (-0.45, 0.42), "C", fs=13)
for m, t in (((2.0, 0.35), "①"), ((6.0, 0.35), "②")):
    label(ax, m, t, fs=15)
dim(ax, A, B, "$a$", off=(0, -1.1)); dim(ax, B, C, "$a$", off=(0, -1.1))
arrow(ax, (-0.8, 1.2), (0.0, 1.2), color=STRUCT, lw=1.2, ms=9); label(ax, (0.2, 1.2), "X", fs=10)
arrow(ax, (-0.8, 1.2), (-0.8, 1.9), color=STRUCT, lw=1.2, ms=9); label(ax, (-0.8, 2.05), "Y", fs=10)
save(fig, "fig_exemple_poutre")

# ---------- résultats (F = 100 N, a = 400 mm)
F, a = 100.0, 400.0
EJ = 210000 * 8 * 25**3 / 12
qB, tB, tC = -7 * F * a**3 / (96 * EJ), -F * a**2 / (32 * EJ), F * a**2 / (8 * EJ)

def herm(xi, h, v1, t1, v2, t2):
    return v1 * (1 - 3 * xi**2 + 2 * xi**3) + t1 * h * (xi - 2 * xi**2 + xi**3) + v2 * (3 * xi**2 - 2 * xi**3) \
        + t2 * h * (-xi**2 + xi**3)

xi = np.linspace(0, 1, 60)
x = np.r_[xi * a, a + xi * a]
v = np.r_[herm(xi, a, 0, 0, qB, tB), herm(xi, a, qB, tB, 0, tC)]
T2 = np.r_[np.full(60, -11 * F / 16), np.full(60, 5 * F / 16)]
Mf3 = np.r_[-3 * F * a / 8 + 11 * F / 16 * xi * a, 5 * F * a / 16 - 5 * F / 16 * xi * a]

fig, axs = plt.subplots(3, 1, figsize=(9, 6.6), sharex=True)
sty = dict(lw=1.8)
ax = axs[0]
ax.plot(x, v, color=DISP, **sty); ax.axhline(0, color=STRUCT, lw=2.5)
ax.plot([a], [qB], "o", color=DISP)
ax.annotate("$v_B = -\\dfrac{7Fa^3}{96\\,EJ}$ = −0,213 mm", (a, qB), (a + 90, qB - 0.035), fontsize=10, va="top")
ax.annotate("$\\theta_C = \\dfrac{Fa^2}{8\\,EJ}$", (2 * a, 0), (2 * a - 150, -0.13), fontsize=10,
            arrowprops=dict(arrowstyle="->", color="#555", lw=0.8))
ax.set_ylabel("déformée $v$ (mm)"); ax.set_ylim(-0.34, 0.08)
ax = axs[1]
ax.axhline(0, color=STRUCT, lw=2.5)
ax.fill_between(x, T2, 0, where=T2 > 0, color=POS, alpha=0.25, step="mid")
ax.fill_between(x, T2, 0, where=T2 < 0, color=NEG, alpha=0.25, step="mid")
ax.plot(x, T2, color=STRUCT, lw=1.2)
label(ax, (a / 2, -11 * F / 16 + 8), "$T_2 = -\\dfrac{11F}{16}$ = −68,75 N", fs=10, va="bottom")
label(ax, (1.5 * a, 5 * F / 16 + 10), "$T_2 = \\dfrac{5F}{16}$ = 31,25 N", fs=10, va="bottom")
ax.set_ylabel("$T_2$ (N)"); ax.set_ylim(-110, 75)
ax = axs[2]
ax.axhline(0, color=STRUCT, lw=2.5)
yy = -Mf3  # moments reportés côté fibres tendues (selon −x2), comme dans le logiciel
ax.fill_between(x, yy, 0, where=Mf3 >= 0, color=POS, alpha=0.25, interpolate=True)
ax.fill_between(x, yy, 0, where=Mf3 <= 0, color=NEG, alpha=0.25, interpolate=True)
ax.plot(x, yy, color=STRUCT, lw=1.2)
label(ax, (15, 3 * F * a / 8 + 2500), "$M_{f3}(A) = -\\dfrac{3Fa}{8}$ = −15 000 N·mm", fs=10, ha="left", va="bottom")
label(ax, (a + 60, -5 * F * a / 16 + 3500), "$M_{f3}(B) = \\dfrac{5Fa}{16}$ = 12 500 N·mm", fs=10, ha="left", va="top")
ax.set_ylabel("$M_{f3}$ (N·mm)\ncôté fibres tendues"); ax.set_ylim(-19000, 23000)
ax.set_yticks([-12500, 0, 15000]); ax.set_yticklabels(["12 500", "0", "−15 000"])
ax.set_xlabel("X (mm)"); ax.set_xticks([0, a, 2 * a]); ax.set_xticklabels(["A  0", "B  400", "C  800"])
for ax in axs:
    for sp_ in ("top", "right"):
        ax.spines[sp_].set_visible(False)
fig.tight_layout()
save(fig, "fig_exemple_resultats")
