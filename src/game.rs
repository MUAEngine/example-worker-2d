// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Maifee Ul Asad
//
// Author: Maifee Ul Asad

//! A factory floor, simulated by the engine's own rigid-body world.
//!
//! The point of this game is the physics. Crates ride a belt, fall off the
//! end, land, stack, and break if they are dropped too hard; the worker walks
//! on collision geometry and stands on crates. All of it runs through
//! [`mua_physics::World`] with **z pinned to zero** — a 3D solver restricted to
//! a plane is exactly a 2D solver, and using the real one is the only way this
//! tests anything.
//!
//! What a 2D game wants that a 3D world does not give it is written down as it
//! is found, in the README, because that list is the reason to build this.

use mua_math::Vec3;
use mua_physics::{Body, BodyId, Shape, World as Physics};
use mua_procgen::Rng;

/// Play area width, in game units.
pub const WIDTH: f32 = 1280.0;
/// Play area height.
pub const HEIGHT: f32 = 720.0;

/// Height of the factory floor.
pub const FLOOR: f32 = 90.0;

/// Where the belt's surface sits.
///
/// Working height: a worker standing on the floor has to be able to reach a
/// crate on it. It sat at 430 to begin with, which looked like the reference
/// photograph and meant the belt was three hundred units above anything the
/// worker could touch — a factory nobody can work in.
pub const BELT_Y: f32 = 200.0;
/// Left end of the belt.
pub const BELT_LEFT: f32 = 120.0;
/// Right end, where crates fall off.
pub const BELT_RIGHT: f32 = 700.0;
/// How fast the belt carries a crate, units per second.
pub const BELT_SPEED: f32 = 150.0;

/// Half-extent of a crate.
pub const CRATE: f32 = 26.0;

/// The truck's loading bay: anything resting inside it is loaded.
pub const TRUCK_X: f32 = 1_020.0;
/// Half-width of the bay.
pub const TRUCK_HALF: f32 = 130.0;
/// Floor of the truck bed.
pub const TRUCK_FLOOR: f32 = FLOOR + 40.0;

/// Worker half-extents.
pub const WORKER: Vec3 = Vec3::new(18.0, 34.0, 10.0);

/// How fast the worker walks, units per second.
const WALK: f32 = 260.0;
/// Upward speed of a jump.
const JUMP: f32 = 560.0;
/// Climbing speed on a ladder.
const CLIMB: f32 = 200.0;

/// The ladder's centre and extents, which is where gravity stops applying.
pub const LADDER_X: f32 = 840.0;
/// Half-width of the ladder's reachable column.
pub const LADDER_HALF: f32 = 26.0;
/// Top of the ladder, which is the walkway it serves.
pub const WALKWAY_Y: f32 = 300.0;

/// A crate that touches the factory floor is lost.
///
/// Not a speed threshold. These are fragile goods on a concrete floor, and the
/// rule a player can hold in their head — *it must never touch the ground* —
/// is worth more than a number they cannot see. It also makes the belt's end a
/// real deadline rather than a soft one.
pub const FLOOR_IS_FATAL: bool = true;

/// What a crate is worth when it reaches the truck.
pub const CRATE_VALUE: i64 = 25;
/// What a broken crate costs.
pub const BREAKAGE_COST: i64 = 15;

/// One crate.
#[derive(Clone, Copy, Debug)]
pub struct Crate {
    /// Its body in the physics world, while it has one.
    pub body: Option<BodyId>,
    /// Where it is, mirrored out of the physics world for drawing.
    pub position: Vec3,
    /// How fast it is going, for the landing test.
    ///
    /// Measured from how far it **moved**, not read from the body. A body
    /// resting on the floor in this engine keeps integrating gravity into its
    /// velocity while the solver holds its position still, so `body.velocity`
    /// climbs without bound on something that is not moving at all — and a
    /// crate sitting on the floor "breaks" a second after it lands.
    pub velocity: Vec3,
    /// Where it was last step, which is what makes that measurement possible.
    previous: Vec3,
    /// The fastest it has been falling since it was last at rest.
    ///
    /// The step a crate lands on is the step the solver stops it, so the
    /// movement measured *then* is already small. The speed that matters is
    /// the one it carried into the contact, which is this.
    pub peak_fall: f32,
    /// Set once it has been counted into the truck.
    pub loaded: bool,
    /// Set when it broke.
    pub broken: bool,
    /// Seconds since it broke, so the pieces can fade.
    pub broken_age: f32,
    /// Whether the worker is holding it.
    pub carried: bool,
    /// Which colour it wears.
    pub tint: usize,
}

/// Something worth a sound or a number on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A crate was picked up.
    Picked,
    /// A crate was loaded, for this much.
    Loaded(i64),
    /// A crate broke, costing this much.
    Broke(i64),
}

/// The whole factory.
pub struct World {
    /// The engine's rigid-body world.
    pub physics: Physics,
    /// Everything on the floor.
    pub crates: Vec<Crate>,
    /// The worker's body.
    pub worker: BodyId,
    /// Where the worker is, mirrored for drawing.
    pub worker_position: Vec3,
    /// Which way the worker faces, for drawing.
    pub facing: f32,
    /// The crate being carried, if any.
    pub carrying: Option<usize>,
    /// Money earned, which can go negative if enough is broken.
    pub money: i64,
    /// Crates loaded.
    pub loaded: u32,
    /// Crates broken.
    pub broken: u32,
    /// Whether the worker is on something solid.
    pub grounded: bool,
    /// Whether the worker is on the ladder.
    pub on_ladder: bool,
    /// Seconds until the next crate is put on the belt.
    next_crate: f32,
    /// What happened this frame.
    pub events: Vec<Event>,
    rng: Rng,
}

/// What the player is asking for this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Intent {
    /// -1 left, +1 right.
    pub walk: f32,
    /// -1 down, +1 up — only meaningful on a ladder.
    pub climb: f32,
    /// Jump this frame.
    pub jump: bool,
    /// Pick up or drop this frame.
    pub grab: bool,
}

impl World {
    /// A factory with its static geometry in place.
    pub fn new(seed: u64) -> Self {
        let mut physics = Physics::new();
        physics.set_gravity(Vec3::new(0.0, -1_200.0, 0.0));

        // The floor, the walkway and the truck bed are static boxes. A static
        // body is one with infinite mass, which this engine spells as a mass
        // of zero.
        for (centre, half) in Self::statics() {
            physics.add(Body::fixed(centre, Shape::Aabb { half_extents: half }).with_friction(0.9));
        }

        let worker = physics.add(
            Body::dynamic(
                Vec3::new(300.0, FLOOR + WORKER.y + 2.0, 0.0),
                Shape::Aabb { half_extents: WORKER },
                70.0,
            )
            .with_friction(0.6)
            // A character that tips over is a ragdoll, not a worker. Angular
            // motion is switched off by damping it to nothing and zeroing it
            // every step — the engine has no "lock rotation" flag, which is
            // the first thing a 2D game wants from it.
            .with_angular_damping(1.0),
        );

        Self {
            physics,
            crates: Vec::new(),
            worker,
            worker_position: Vec3::new(300.0, FLOOR + WORKER.y + 2.0, 0.0),
            facing: 1.0,
            carrying: None,
            money: 0,
            loaded: 0,
            broken: 0,
            grounded: false,
            on_ladder: false,
            next_crate: 1.0,
            events: Vec::new(),
            rng: Rng::new(seed),
        }
    }

    /// The static collision geometry: the floor, the walkway, and the truck.
    fn statics() -> Vec<(Vec3, Vec3)> {
        vec![
            // Floor.
            (Vec3::new(WIDTH * 0.5, FLOOR * 0.5, 0.0), Vec3::new(WIDTH, FLOOR * 0.5, 40.0)),
            // The belt itself. It is a *surface* as far as the solver is
            // concerned — a static box whose top is at `BELT_Y` — and a
            // conveyor only in that `drive_belt` rewrites the velocity of
            // whatever rests on it. Without this body the crates fall through
            // the belt and the game has no belt at all.
            (
                Vec3::new((BELT_LEFT + BELT_RIGHT) * 0.5, BELT_Y - 10.0, 0.0),
                Vec3::new((BELT_RIGHT - BELT_LEFT) * 0.5, 10.0, 40.0),
            ),
            // The walkway the ladder serves.
            (Vec3::new(WIDTH * 0.5 - 120.0, WALKWAY_Y, 0.0), Vec3::new(260.0, 12.0, 40.0)),
            // The truck bed, and a tailgate so crates do not slide out.
            (Vec3::new(TRUCK_X, TRUCK_FLOOR - 12.0, 0.0), Vec3::new(TRUCK_HALF, 12.0, 40.0)),
            (Vec3::new(TRUCK_X + TRUCK_HALF, TRUCK_FLOOR + 50.0, 0.0), Vec3::new(10.0, 60.0, 40.0)),
            // No wall on the left: that is the side the worker loads from,
            // and a wall there is a wall he cannot get past. A crate can slide
            // back out of the open side, which is a hazard and not a bug.
        ]
    }

    /// Puts a crate on the left end of the belt.
    pub fn spawn_crate(&mut self) {
        let position = Vec3::new(BELT_LEFT, BELT_Y + CRATE + 2.0, 0.0);
        let body = self.physics.add(
            Body::dynamic(position, Shape::Aabb { half_extents: Vec3::splat_xy(CRATE) }, 18.0)
                .with_friction(0.8)
                .with_angular_damping(1.0),
        );
        self.crates.push(Crate {
            body: Some(body),
            position,
            velocity: Vec3::ZERO,
            previous: position,
            peak_fall: 0.0,
            loaded: false,
            broken: false,
            broken_age: 0.0,
            carried: false,
            tint: self.rng.range_u32(0, 3) as usize,
        });
    }

    #[cfg(test)]
    /// Stops the belt feeding new crates.
    ///
    /// For a test that wants to watch one crate: otherwise the belt keeps
    /// delivering, those crates reach the end, break, and move the money the
    /// test is asserting on.
    pub fn stop_spawning(&mut self) {
        self.next_crate = f32::INFINITY;
    }

    #[cfg(test)]
    /// Moves a crate somewhere, as if it had always been there.
    ///
    /// Not just `body.position = ...`: the speed this game judges impacts by
    /// is measured from how far a crate moved, so a teleport reads as a fall
    /// at twenty thousand units a second and the crate shatters on arrival.
    /// Anything that relocates a crate — a test, a respawn, a level reset —
    /// has to clear that history too.
    pub fn place_crate(&mut self, index: usize, at: Vec3) {
        let Some(item) = self.crates.get_mut(index) else { return };
        if let Some(body) = item.body.and_then(|id| self.physics.body_mut(id)) {
            body.position = at;
            body.velocity = Vec3::ZERO;
        }
        item.position = at;
        item.previous = at;
        item.velocity = Vec3::ZERO;
        item.peak_fall = 0.0;
    }

    /// One step of the factory.
    pub fn update(&mut self, dt: f32, intent: Intent) {
        self.events.clear();
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);

        self.next_crate -= dt;
        if self.next_crate <= 0.0 {
            self.next_crate = 2.4;
            self.spawn_crate();
        }

        self.drive_worker(dt, intent);
        self.drive_belt();
        self.physics.step(dt);
        self.sync(dt);
        self.settle(dt);

        if intent.grab {
            self.grab();
        }
    }

    /// Applies the player's intent to the worker's body.
    fn drive_worker(&mut self, dt: f32, intent: Intent) {
        let position = self.worker_position;
        self.on_ladder = (position.x - LADDER_X).abs() < LADDER_HALF
            && position.y > FLOOR
            && position.y < WALKWAY_Y + 60.0;

        // A ray straight down finds the floor, a crate, or the walkway — the
        // engine's raycast doing the one job a platformer always needs.
        self.grounded = self.ground_under(position).is_some();

        let Some(body) = self.physics.body_mut(self.worker) else { return };

        // Velocity is set rather than forced. A character driven by forces
        // accelerates and slides, which is right for a crate and wrong for a
        // person.
        body.velocity.x = intent.walk * WALK;
        if intent.walk.abs() > 0.01 {
            self.facing = intent.walk.signum();
        }

        if self.on_ladder && intent.climb.abs() > 0.01 {
            // Held against gravity while climbing: the velocity is rewritten
            // every step, so the acceleration gravity applied in between is
            // simply overwritten. A 2D game would rather say "this body
            // ignores gravity for now", which the engine has no word for.
            body.velocity.y = intent.climb * CLIMB;
        } else if intent.jump && self.grounded {
            body.velocity.y = JUMP;
        }

        // Rotation locked, every step. See the note in `new`.
        body.angular_velocity = Vec3::ZERO;
        let _ = dt;
    }

    /// What the worker is standing on, if anything.
    fn ground_under(&self, position: Vec3) -> Option<BodyId> {
        // Started just **below** the feet. A ray from inside the worker's own
        // box hits the worker first — `raycast` returns the nearest hit and
        // nothing else — and then the floor behind it is never seen, which
        // reads as a character that can never jump.
        let origin = Vec3::new(position.x, position.y - WORKER.y - 1.0, 0.0);
        let ray =
            mua_physics::Ray { origin, direction: Vec3::new(0.0, -1.0, 0.0), max_distance: 10.0 };
        let hit = self.physics.raycast(ray)?;
        (hit.distance <= 6.0 && hit.body != self.worker).then_some(hit.body)
    }

    /// Carries crates along the belt.
    ///
    /// The belt is not a body. It is a region that overwrites the horizontal
    /// velocity of whatever rests on it, which is what a conveyor is — and
    /// what a 3D rigid-body world has no concept of.
    fn drive_belt(&mut self) {
        for item in &self.crates {
            if item.carried || item.broken {
                continue;
            }
            let Some(id) = item.body else { continue };
            let on_belt = item.position.x > BELT_LEFT - CRATE
                && item.position.x < BELT_RIGHT
                && (item.position.y - (BELT_Y + CRATE)).abs() < 10.0;
            if !on_belt {
                continue;
            }
            if let Some(body) = self.physics.body_mut(id) {
                body.velocity.x = BELT_SPEED;
            }
        }
    }

    /// Copies the physics world's state back out for the game to read.
    fn sync(&mut self, dt: f32) {
        if let Some(body) = self.physics.body_mut(self.worker) {
            // Rotation is locked *after* the step as well as before it: the
            // solver puts spin back on every contact, and a worker who starts
            // each frame upright still spends the frame tipping.
            body.angular_velocity = Vec3::ZERO;
            body.orientation = mua_math::Quat::IDENTITY;
            self.worker_position = body.position;
        }
        for item in &mut self.crates {
            if let Some(body) = item.body.and_then(|id| self.physics.body(id)) {
                item.previous = item.position;
                item.position = body.position;
                // The real speed, from the distance covered. See the note on
                // the field.
                item.velocity = (item.position - item.previous) / dt;
                let descending = (-item.velocity.y).max(0.0);
                if descending > 1.0 {
                    item.peak_fall = item.peak_fall.max(descending);
                } else if item.velocity.length() < 20.0 {
                    // At rest: forget the fall, so a crate that survived one
                    // landing is not broken by the next nudge.
                    item.peak_fall = 0.0;
                }
            }
        }
    }

    /// Breaks what landed too hard, loads what is in the truck, and clears up.
    fn settle(&mut self, dt: f32) {
        let mut events = Vec::new();
        let mut remove: Vec<BodyId> = Vec::new();

        for item in &mut self.crates {
            if item.broken {
                item.broken_age += dt;
                continue;
            }
            if item.carried || item.loaded {
                continue;
            }

            // On the floor, however gently it got there.
            let landed = item.position.y < FLOOR + CRATE + 8.0;
            if FLOOR_IS_FATAL && landed {
                item.broken = true;
                if let Some(body) = item.body.take() {
                    remove.push(body);
                }
                events.push(Event::Broke(BREAKAGE_COST));
                continue;
            }

            // In the truck and no longer moving.
            let in_bay = (item.position.x - TRUCK_X).abs() < TRUCK_HALF
                && item.position.y > TRUCK_FLOOR - 10.0;
            if in_bay && item.velocity.length() < 40.0 {
                item.loaded = true;
                events.push(Event::Loaded(CRATE_VALUE));
            }
        }

        for body in remove {
            self.physics.remove(body);
        }
        for event in &events {
            match event {
                Event::Loaded(value) => {
                    self.money += value;
                    self.loaded += 1;
                }
                Event::Broke(cost) => {
                    self.money -= cost;
                    self.broken += 1;
                }
                Event::Picked => {}
            }
        }
        self.events.extend(events);

        // Broken pieces are kept briefly so they can be seen, then forgotten.
        self.crates.retain(|item| !(item.broken && item.broken_age > 1.5));
    }

    /// Picks up the nearest crate, or puts down the one being carried.
    fn grab(&mut self) {
        if let Some(index) = self.carrying.take() {
            self.drop_crate(index);
            return;
        }
        let worker = self.worker_position;
        let mut best: Option<(f32, usize)> = None;
        for (index, item) in self.crates.iter().enumerate() {
            if item.carried || item.broken || item.loaded {
                continue;
            }
            // Generous, because the belt is above head height and a worker
            // reaching up for a crate should not have to stand in exactly the
            // right spot.
            let distance = (item.position - worker).length();
            if distance < 130.0 && best.is_none_or(|(nearest, _)| distance < nearest) {
                best = Some((distance, index));
            }
        }
        let Some((_, index)) = best else { return };

        // Carried crates leave the physics world entirely. Keeping them in it
        // and constraining them to the worker needs a joint, which this engine
        // does not have — and a crate dragged by a spring fights the walls.
        if let Some(body) = self.crates[index].body.take() {
            self.physics.remove(body);
        }
        self.crates[index].carried = true;
        self.carrying = Some(index);
        self.events.push(Event::Picked);
    }

    /// Puts a carried crate back into the world, in front of the worker.
    fn drop_crate(&mut self, index: usize) {
        let Some(item) = self.crates.get_mut(index) else { return };
        let at = Vec3::new(
            self.worker_position.x + self.facing * (WORKER.x + CRATE + 4.0),
            self.worker_position.y,
            0.0,
        );
        let body = self.physics.add(
            Body::dynamic(at, Shape::Aabb { half_extents: Vec3::splat_xy(CRATE) }, 18.0)
                .with_friction(0.8)
                .with_angular_damping(1.0),
        );
        item.body = Some(body);
        item.carried = false;
        item.position = at;
        item.previous = at;
        item.velocity = Vec3::ZERO;
        item.peak_fall = 0.0;
    }

    /// Where a carried crate is drawn.
    pub fn carried_position(&self) -> Option<Vec3> {
        self.carrying.map(|_| {
            Vec3::new(self.worker_position.x, self.worker_position.y + WORKER.y + CRATE, 0.0)
        })
    }
}

/// A convenience the engine's `Vec3` does not have: a square in the XY plane
/// with a fixed depth, which is what every body in a 2D game is.
trait SplatXy {
    fn splat_xy(half: f32) -> Vec3;
}

impl SplatXy for Vec3 {
    fn splat_xy(half: f32) -> Vec3 {
        Vec3::new(half, half, 40.0)
    }
}
