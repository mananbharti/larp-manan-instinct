# Keyboard controls (larp-manan-instinct build)

The Xbox build reads a gamepad; larp's keyboard stand-in pad maps as follows
(from `crates/larp-hle/src/modules/gameinput.rs`, FALLBACK_BUTTONS):

| Keyboard | Gamepad | In-game effect |
|---|---|---|
| W/A/S/D | left stick | walk / steer (in menus: nothing) |
| I/J/K/L | right stick | camera |
| Z | LT | aim / brake-reverse |
| **C** | RT | **vehicle throttle** / fire |
| Enter | A | confirm, Retry on fail screens |
| Backspace | B | back / cancel |
| X | X | reload etc. |
| Y | Y | enter/exit vehicle |
| Q / E | LB / RB | |
| F | L3 | |
| H | R3 | |
| Esc | Menu | pause |
| Tab | View | map |

## Why W does not drive vehicles

The game reads the RT trigger for throttle. The stand-in pad binds RT to C.
Binding W to RT as well would fire/aim whenever walking (RT on foot), so the
mapping stays as upstream defines it. A vehicle-aware W-throttle would need
game-state knowledge larp does not have; if it ever annoys enough, the
honest fix is a remap layer in gameinput.rs, not a dual binding.
