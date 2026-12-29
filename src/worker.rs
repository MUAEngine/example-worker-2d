// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Maifee Ul Asad
//
// Author: Maifee Ul Asad

//! A foreman who works the shift by himself.
//!
//! For `make demo`, and for the self-check: a shift that earns nothing means
//! something broke that the unit tests did not catch.

use mua_math::Vec3;

use crate::game::{Intent, World, CRATE, TRUCK_FLOOR, TRUCK_X, WORKER};

/// How close the foreman walks before reaching out.
///
/// Wide enough that he stops *beside* a crate rather than on top of it. A
/// worker standing where a crate is pushes it away — the solver separates two
/// overlapping boxes — and then grabs at nothing, forever.
const REACH: f32 = 56.0;

/// The hand that works the belt.
#[derive(Default)]
pub struct Foreman {
    /// Frames to keep holding the grab key off, so a press is a press.
    cooldown: f32,
    /// Where he was last frame, to notice when he has stopped moving.
    last_x: f32,
    /// How long he has been walking into something.
    stuck: f32,
}

impl Foreman {
    /// A foreman at the start of his shift.
    pub fn new() -> Self {
        Self::default()
    }

    /// What to do this frame.
    pub fn decide(&mut self, world: &World) -> Intent {
        self.cooldown = (self.cooldown - 1.0).max(0.0);
        let mut intent = Intent::default();
        let me = world.worker_position;

        // Walking into something and getting nowhere. The truck bed is a step
        // up, and without this he presses himself against it for the whole
        // shift — which is exactly what he did the first time.
        let moved = (me.x - self.last_x).abs();
        self.last_x = me.x;
        if moved < 0.5 {
            self.stuck += 1.0;
        } else {
            self.stuck = 0.0;
        }
        let blocked = self.stuck > 6.0;
        // Long enough stuck and jumping is not working: back off and try the
        // approach again. Without this he can wedge himself against a crate
        // and spend the rest of the shift there.
        if self.stuck > 45.0 {
            if self.stuck > 70.0 {
                self.stuck = 0.0;
            }
            intent.walk = -1.0;
            intent.jump = true;
            return intent;
        }

        // Carrying: take it to the truck and drop it in.
        if world.carrying.is_some() {
            let over_bay = (me.x - TRUCK_X).abs() < 60.0;
            if over_bay && me.y > TRUCK_FLOOR {
                if self.cooldown <= 0.0 {
                    intent.grab = true;
                    self.cooldown = 12.0;
                }
                return intent;
            }
            intent.walk = toward(me.x, TRUCK_X);
            // The truck bed is a step up from the floor, so the way in is a
            // hop — taken when the walk stops making progress.
            if blocked && me.y < TRUCK_FLOOR + WORKER.y {
                intent.jump = true;
            }
            return intent;
        }

        // Otherwise go and get the nearest crate that is still worth having.
        let Some(target) = nearest(world, me) else {
            return intent;
        };
        if (me.x - target.x).abs() < REACH && (me.y - target.y).abs() < 130.0 {
            if self.cooldown <= 0.0 {
                intent.grab = true;
                self.cooldown = 12.0;
            }
            return intent;
        }
        intent.walk = toward(me.x, target.x);
        if blocked {
            intent.jump = true;
        }
        intent
    }
}

/// `-1`, `0` or `+1` toward a target.
fn toward(from: f32, to: f32) -> f32 {
    if (to - from).abs() < 6.0 {
        0.0
    } else {
        (to - from).signum()
    }
}

/// The nearest crate worth picking up.
fn nearest(world: &World, me: Vec3) -> Option<Vec3> {
    world
        .crates
        .iter()
        .filter(|c| !c.broken && !c.loaded && !c.carried)
        // The belt is overhead, so anything up to a reach above counts.
        .filter(|c| c.position.y < me.y + 130.0)
        .map(|c| (((c.position - me).length()), c.position))
        .fold(None, |best: Option<(f32, Vec3)>, (d, p)| match best {
            Some((nearest, _)) if nearest <= d => best,
            _ => Some((d, p)),
        })
        .map(|(_, p)| p)
        .map(|p| Vec3::new(p.x, p.y + CRATE, 0.0))
}
