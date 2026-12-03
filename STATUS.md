# Storage Drawers 2.3.0 verification

Target build: Sunrise Dev `dev-2026-12-02-814d486`, SDK
`814d486a73389a36d02a4e5b1e04e43edd13a439`.

- Linux VM at `0a54e21`: all-targets check, six unit tests and build passed.
- The pinned SDK tool built the native source package at `9765020` on the VM.
  It reports the package was made for Dev `814d486`. Test package SHA-256:
  `1acfc1088adc0d40325ed16d7dd4ff508e0e3798cef08bd8c7481751942b8575`.
- The release-mode check in the VM Git checkout requires at least one
  project-page screenshot.
- The drawer-only native build passed the launcher verifier. A native build
  with GuideME 0.1.5 compiled both mods, then launcher 1.3.11 rejected the
  SDK output before the game could start. The GuideME compatibility check
  remains open.
- The first Windows candidate passed 28 functional checks after the harness
  switched to authoritative teleport and waited for the client chunks. An
  independent game restart still returned five gold ingots from the same
  half drawer. Visual inspection exposed a missing drawer screen background,
  despite the screen opening. The drawer and framing table now use the SDK's
  logical GUI sprite identifiers and require a fresh visual check.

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

### First public-build pair

Windows offscreen at 1280 × 720 logical, 2240 × 1260 rendered at 175% scaling,
seed 814486, render and simulation distance 8. Compared the public executable
to the optimized native build
`native-814d486-e816414b8e07`, with the same built-in mods and matching
settings. The table reports client CPU means and server whole-tick wall time.
All units are milliseconds.

| Workload | Client baseline → drawers | Added client | Server baseline → drawers | Added server |
|---|---:|---:|---:|---:|
| 32 filled drawers, idle | 0.295 → 0.398 | +0.103 | 2.224 → 2.318 | +0.094 |
| Walk past 32 drawers while four hoppers feed them | 0.437 → 0.569 | +0.132 | 2.087 → 2.673 | +0.586 |
| 192 empty drawers | 0.265 → 0.332 | +0.067 | 2.084 → 2.188 | +0.104 |
| 192 filled drawers, stress | 0.265 → 0.670 | +0.405 | 2.084 → 2.589 | +0.505 |

The matched normal-play maximums were 2.080 → 2.223 ms client CPU and
2.565 → 3.319 ms server tick wall time. In the separate stationary hopper
window the client CPU maxima were 5.800 → 6.987 ms. The windows provide no
per-frame attribution for that difference.

Normal play spent 0.026 → 0.168 ms per tick in the server's block-entity
pass. Vanilla natural spawning also varied by +0.252 ms per tick in that
pair. Idle and stress increased the server block-entity pass by 0.001 and
0.002 ms per tick respectively. The client's block-entity geometry pass
was 0.002 ms per frame on the plank controls and 0.051 ms at 32 filled
drawers, 0.032 ms at 192 empty drawers, and 0.255 ms at 192 filled drawers.
The transfer probe confirmed 48 cobblestone in the monitored drawer's
fourth slot during the capture.

The hopper insertion candidate validates and updates the same decoded drawer
instead of decoding its block-entity state twice. Its measured effect is
pending a fresh pair with natural spawning disabled on both sides. The same
candidate uses the logical atlas identifiers for both screen backgrounds, as
documented by Dev `814d486`'s native sprite API. Its Linux all-targets check,
six unit tests, native package build and fit check passed. Candidate SHA-256:
`836d9a2065ae516c9c615f49a8bc8a601fec4aaca0d032893c562d1ae74d3a18`.
