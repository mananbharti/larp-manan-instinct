# Manan's laptop: milestone ledger and settings

Machine: RTX 4060 Laptop 8 GB, i7-14650HX (8P+8E), 16 GB DDR5, Windows 11,
1920x1080. Layer defaults: DLSS + frame generation 2x.

## How to measure

FPS: the layer's frame line / HUD overlay, same spot on the map, same time
of day in-game, 60 s per run. RAM: the `memory:` line in `play.log` (once a
minute) — "process N MB private and resident" plus per-pool breakdown; take
the steady-state value 5 minutes into a drive.

## Ledger

| Milestone | Change | FPS (avg / 1% low) | RAM (resident MB) | Settings |
|---|---|---|---|---|
| M1 | main @ 4cca837 (stock port) | 22-27 native, 48-64 with DLSS + FG 2x (his laptop, measured) | TBD | DLSS + FG 2x, 1080p |
| M2 | + `cpu-hybrid-hotpaths-rebased` (rebased upstream #394) | TBD | TBD | same |
| M3 | + `shadow-wide-small-rebased` (rebased upstream #999) | TBD | TBD | same |

Expected: M2 and M3 cut CPU-side submit overhead and thread wake storms —
they mainly lift the 1% lows and frame-time consistency, not peak FPS.

## Settings notes for 16 GB RAM

Defaults already scale: DirectStorage workers cap at 4 for 16 GB, staging
32 MB, snapshot pool 64 MB, kept mips 320 MB on an 8 GB card.

| Knob | Suggestion | Why / trade-off |
|---|---|---|
| `LARP_KEPT_MIPS_MB=128` | try | Frees up to ~192 MB host RAM vs the 320 default; textures may re-read when revisiting an area. Measure. |
| `LARP_HOST_RAM_FLOOR_MB=1536` | try | Default 768. Higher keeps fewer copies card-side when RAM is tight — may also ease the 8 GB VRAM eviction thrash of #3789. Hypothesis, measure. |
| `LARP_KEEP_DRAWN_PIPELINES=0` | only if RAM is tight | Saves RAM, brings back first-use pipeline hitches. Last resort. |
| `LARP_MEMORY_ORPHANS=1` | experimental | Lets go of dead buffers' host copies. Upstream marks it unchecked in play (#468) — try it, watch for one-frame visual zeros. |

Nothing here commits money or posts upstream; all local to this repo.
