from common import *

L = 4.0
x = np.linspace(0, L, 300)
kEA = 4.493409457909064
cases = [
    ("encastré–encastré", "E", "E", 1 - np.cos(2 * np.pi * x / L), "$4\\pi^2 EJ/L^2$", "$L/2$", [L / 4, 3 * L / 4]),
    ("encastré–articulé", "E", "A", np.sin(kEA * x / L) - kEA * x / L - kEA * np.cos(kEA * x / L) + kEA,
     "$20{,}19\\,EJ/L^2$", "$0{,}699\\,L$", [(1 - np.pi / kEA) * L, L]),
    ("articulé–articulé", "A", "A", np.sin(np.pi * x / L), "$\\pi^2 EJ/L^2$", "$L$", [0, L]),
    ("encastré–libre", "E", "L", 1 - np.cos(np.pi * x / (2 * L)), "$\\pi^2 EJ/4L^2$", "$2L$", None),
]
fig, axs = plt.subplots(1, 4, figsize=(11, 5.4))
for ax, (title, bot, top, v, Fc, Lf, infl) in zip(axs, cases):
    ax.set_aspect("equal"); ax.axis("off"); ax.set_xlim(-2.0, 1.4); ax.set_ylim(-1.5, L + 1.6)
    v = v / np.max(np.abs(v)) * 0.75
    ax.plot([0, 0], [0, L], color=GREY, lw=1, ls="--")
    ax.plot(-v, x, color=STRUCT, lw=2.8)
    # pied
    if bot == "E":
        fixed(ax, (0, 0), "down", size=0.45)
    else:
        pin(ax, (0, 0))
    # tête
    if top == "E":
        for s in (-1, 1):
            ax.plot([s * 0.12, s * 0.12], [L - 0.35, L + 0.35], color=STRUCT, lw=1.6)
        ax.plot([-0.12, 0.12], [L + 0.35, L + 0.35], color=STRUCT, lw=1.6)
        label(ax, (0.62, L + 0.05), "glissière", fs=8, color="#666")
    elif top == "A":
        ax.add_patch(Circle((0, L), 0.07, fc="white", ec=STRUCT, lw=1.4, zorder=6))
        for s in (-1, 1):
            ax.plot([s * 0.3, s * 0.3], [L - 0.35, L + 0.35], color=STRUCT, lw=1.4)
            ax.add_patch(Circle((s * 0.19, L), 0.09, fc="white", ec=STRUCT, lw=1.0))
    xt = -v[-1] if top == "L" else 0.0
    arrow(ax, (xt, L + 1.2), (xt, L + 0.1), color=LOAD, lw=1.8)
    label(ax, (xt + 0.25, L + 1.0), "P", color=LOAD, fs=11)
    if infl:
        for xx in infl:
            k = np.argmin(np.abs(x - xx))
            ax.plot(-v[k], xx, "o", ms=5, color=LOAD, zorder=8)
        ax.plot([0.75, 0.75], infl, color=DISP, lw=1.2)
        for xx in infl:
            ax.plot([0.68, 0.82], [xx, xx], color=DISP, lw=1.2)
        label(ax, (1.05, np.mean(infl)), "$L_f$", color=DISP, fs=11)
    label(ax, (-0.3, -0.85), title, fs=10)
    label(ax, (-0.3, -1.3), f"$P_{{cr}}$ = {Fc},  $L_f$ = {Lf}", fs=9.5, color="#333")
fig.suptitle("Modes de flambement et longueurs de flambement $L_f$ ($P_{cr} = \\pi^2 EJ/L_f^2$) ; "
             "points rouges : points d'inflexion (moment nul)", fontsize=10, y=0.04)
fig.tight_layout(rect=(0, 0.05, 1, 1))
save(fig, "fig_flambement_cl")
