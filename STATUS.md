# Storage Drawers 2.3.0 verification

Target build: Sunrise Dev `dev-2026-12-02-814d486`, SDK
`814d486a73389a36d02a4e5b1e04e43edd13a439`.

- Linux VM at `0a54e21`: all-targets check, six unit tests and build passed.
- The pinned SDK tool built the native source package on the VM. Test package
  SHA-256: `549ccff54289b6a2f07cef44d804fb45d65979ab209658a1ffccccd3c11ee620`.
- The release-mode check requires a page screenshot and a Git checkout. The
  first invocation used a source archive and returned both requirements.
- Windows in-game regression, appearance, GuideME, actual restart and reload,
  and performance captures on the public build are pending.

## Millisecond budget

Targets are at most 0.1 ms added per client frame and server tick and no
mod-attributable normal-play hitch over 1 ms.

The older unpublished `54595dff31` run reported 3.59 ms CPU per frame for
192 filled 2×2 drawers with three items, quantify text and status bars per
drawer, and 1.37 ms after replacing the wall with planks. The first plank
sample measured 3.28 ms. The 2.22 ms difference against the final sample is a
stress signal with substantial baseline drift. It gives no public-build
server-tick or normal-play hitch result.

The new paired test is staged for a Windows PC with a Core i9-10850K,
GeForce RTX 5070 Ti and 32 GB RAM. It uses fresh worlds with the same seed,
muted options, camera and chunk distances. `tests/perf.sh` records repeated
raw client benchmarks and integrated server captures for 32 idle and
192 stress-case drawers, plus movement beside the wall while four hoppers
are transferring. The baseline uses an oak plank wall and four vanilla
barrels for the hopper phase.

On `814d486`, a retained block-entity draw avoids rerunning the mod's
submission while its inputs match. The engine still visits visible drawer
entities and replays their retained item and geometry data every frame. The
current-build captures will show whether that work is over budget.
