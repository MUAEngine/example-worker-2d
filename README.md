<!--
  SPDX-License-Identifier: MIT
  Copyright (c) 2026 Maifee Ul Asad
-->

# Worker 2D

> Author: **Maifee Ul Asad** · License: **MIT**

A factory floor, and a test of MUA Engine's rigid-body physics in a plane.

```bash
make run     # work the shift
make demo    # it works the shift itself
make test    # the rules and the physics, without a window
```

Crates come down the belt. Take them off, carry them to the truck, drop them
in. **A crate that touches the floor is lost** — so the end of the belt is a
deadline, and that is the whole game.

| | |
|---|---|
| `A` / `D` | walk |
| `W` / `S` | climb the ladder |
| `space` | jump |
| `E` | pick up / put down |

---

## What this is really for

The physics is the point. Everything runs through
[`mua_physics::World`](https://github.com/MUAEngine/physics) with **z pinned to
zero** — a 3D solver restricted to a plane is a 2D solver, and using the real
one is the only way this tests anything. The floor, the belt, the walkway and
the truck bed are static boxes; crates and the worker are dynamic ones.

## What a 2D game wanted that the engine did not have

Written down as it was found. This list is the reason to build the game.

- **No way to lock rotation.** A character that is a box with angular dynamics
  is a ragdoll. The game zeroes `angular_velocity` and resets `orientation`
  **both before and after** the step — before only is not enough, because the
  solver puts spin back on at every contact. A `lock_rotation` flag on a body
  is the fix.
- **A resting body's velocity grows without bound.** The solver holds the
  position still but gravity keeps integrating into `velocity`, so a crate
  asleep on the floor reports hundreds of units per second and climbing. Any
  "has it settled?" or "did it land hard?" test built on `body.velocity` is
  wrong. This game measures speed from **how far a crate actually moved**, and
  the comment on `Crate::velocity` says why.
- **No conveyor.** A belt is a surface that imposes a velocity on what rests on
  it, which a rigid-body world has no concept of. Here it is a static box plus
  a loop that rewrites the horizontal velocity of whatever is on top.
- **No joints**, so a carried crate cannot be attached to the worker. It leaves
  the physics world entirely while carried and is re-created on the way out.
  A crate dragged along by a spring fights every wall it passes.
- **A raycast returns only the nearest hit**, and a ray that starts inside a
  body hits that body. The ground check starts *below* the worker's feet;
  starting at the feet finds the worker himself and nothing behind him, which
  reads as a character who can never jump.
- **Box-box contacts are a single point**, which the physics repository already
  documents. The consequence here is concrete: crates do not stack into a
  tower, they topple and spread along the truck bed, and the worker cannot
  reliably stand on a crate — landing on one shoves it out from under him.
  Manifold contacts would fix both.

## Two bugs this found in the engine

- **The mouse did not work at all.** Not here — in everything. The X11 event
  decoder read button numbers and pointer coordinates from the wrong struct
  offsets, so `Button::Left` was never produced. Fixed in `mua-platform` with
  the layout written out in bytes and tests built from it.
- **`Camera2d` clamps its height positive**, so a y-up game cannot express its
  flip as a negative height. Both example games build the ortho matrix
  directly and say why.

## Design notes

**The floor is fatal, rather than a speed threshold.** The first version broke
a crate that landed faster than 620 units per second. That is a number a player
cannot see, and it made the rules feel arbitrary. *It must never touch the
ground* fits in the head, and it turns the end of the belt into a real
deadline.

**The belt sits at working height.** It was at 430 to match the reference
photograph, which put it three hundred units above anything the worker could
reach — a factory nobody can work in. The tests caught it because the foreman
could never pick anything up.

**The truck's loading side is open.** A wall there is a wall the worker cannot
get past; he spent his first whole shift pressed against it. Crates can slide
back out of the open side, which is a hazard and not a bug.

## It plays itself

`make demo` runs the foreman. He is not clever — nearest crate, carry it to the
truck, jump when walking stops making progress — and he is the self-check: a
shift that loads nothing means something broke that the unit tests did not
catch. He does **not** keep up with the belt, and he is not supposed to.

## Related

- [physics](https://github.com/MUAEngine/physics) — the solver this exercises
- [example-slicer-2d](https://github.com/MUAEngine/example-slicer-2d) — the other 2D example
- [docs](https://github.com/MUAEngine/docs) — why the engine is shaped this way
