from common import *
import scipy.linalg as sl

def herm(xi, h, v1, t1, v2, t2):
    return v1 * (1 - 3 * xi**2 + 2 * xi**3) + t1 * h * (xi - 2 * xi**2 + xi**3) + v2 * (3 * xi**2 - 2 * xi**3) \
        + t2 * h * (-xi**2 + xi**3)

def pcr(n):
    L = 1.0; h = L / n
    k = 1 / h**3 * np.array([[12, 6*h, -12, 6*h], [6*h, 4*h*h, -6*h, 2*h*h], [-12, -6*h, 12, -6*h], [6*h, 2*h*h, -6*h, 4*h*h]])
    g = 1 / (30 * h) * np.array([[36, 3*h, -36, 3*h], [3*h, 4*h*h, -3*h, -h*h], [-36, -3*h, 36, -3*h], [3*h, -h*h, -3*h, 4*h*h]])
    N = 2 * (n + 1); K = np.zeros((N, N)); G = np.zeros((N, N))
    for e in range(n):
        s = slice(2 * e, 2 * e + 4); K[s, s] += k; G[s, s] += g
    f = [d for d in range(N) if d not in (0, N - 2)]
    return sl.eigh(K[np.ix_(f, f)], G[np.ix_(f, f)], eigvals_only=True)[0]

fig, axs = plt.subplots(1, 2, figsize=(10.5, 3.9))
ax = axs[0]
xi = np.linspace(0, 1, 200)
ax.plot(xi, np.sin(np.pi * xi), color=STRUCT, lw=2.2, label="exact : $\\sin(\\pi x/L)$")
v1 = 4 * xi * (1 - xi)
ax.plot(xi, v1, color=NEG, lw=1.8, ls="--", label="1 élément : parabole, $P = 12\\,EJ/L^2$")
p = 16 * (13 - 2 * np.sqrt(31)) / 3
vB = (16 - 2 * p / 15) / (48 - p / 5)        # v_B / (L θ_A)
h = 0.5
x2 = np.r_[xi * h, h + xi * h]
y2 = np.r_[herm(xi, h, 0, 1, vB, 0), herm(xi, h, vB, 0, 0, -1)]
ax.plot(x2, y2 / vB, color=POS, lw=1.8, ls="-.", label=f"2 éléments : $P = {p:.3f}\\,EJ/L^2$".replace(".", "{,}"))
ax.set_xlabel("$x/L$"); ax.set_ylabel("mode normé"); ax.set_ylim(0, 1.12)
ax.legend(frameon=False, fontsize=9, loc="lower center")
ax.set_title("Poteau articulé–articulé : modes approchés", fontsize=10.5)
ax = axs[1]
ns = np.array([1, 2, 4, 8, 16, 32])
err = np.array([pcr(n) / np.pi**2 - 1 for n in ns])
ax.loglog(ns, err * 100, "o-", color=POS, lw=1.6)
ax.loglog(ns, err[1] * 100 * (ns / 2.0) ** -4, color=GREY, ls="--", lw=1, label="pente $n^{-4}$")
for n, e in zip(ns[:4], err[:4]):
    ax.annotate(f"{e*100:.3g} %".replace(".", ","), (n, e * 100), (6, 4), textcoords="offset points", fontsize=9)
ax.set_xlabel("nombre d'éléments $n$"); ax.set_ylabel("erreur sur $P_{cr}$ (%)")
ax.set_xticks(ns); ax.set_xticklabels([str(n) for n in ns])
ax.legend(frameon=False, fontsize=9)
ax.set_title("Convergence par excès (Rayleigh–Ritz)", fontsize=10.5)
for a in axs:
    for sp_ in ("top", "right"):
        a.spines[sp_].set_visible(False)
fig.tight_layout()
save(fig, "fig_flambement_ritz")
print([pcr(n) for n in ns])
