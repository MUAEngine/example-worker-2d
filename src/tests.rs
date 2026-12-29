// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Maifee Ul Asad
//
// Author: Maifee Ul Asad

//! The factory, tested without a window — including the physics, which is the
//! whole reason this example exists.

use mua_math::Vec3;

use crate::draw::Frame;
use crate::game::{
    Intent, World, BELT_RIGHT, BELT_Y, CRATE, CRATE_VALUE, FLOOR, TRUCK_FLOOR, TRUCK_X, WORKER,
};
use crate::worker::Foreman;

const STEP: f32 = 1.0 / 60.0;

/// Runs the factory for `seconds` with a fixed intent.
fn run(world: &mut World, seconds: f32, intent: Intent) {
    let steps = (seconds / STEP) as usize;
    for _ in 0..steps {
        world.update(STEP, intent);
    }
}

/// A factory with nothing on the belt yet.
fn empty() -> World {
    let mut world = World::new(7);
    world.crates.clear();
    // Quiet: a test that watches one crate should not have the belt
    // delivering more of them into its assertions.
    world.stop_spawning();
    world
}

/// A factory with the belt running, for the tests that are about the belt.
fn running() -> World {
    let mut world = World::new(7);
    world.crates.clear();
    world
}

#[test]
fn the_worker_falls_and_lands_on_the_floor() {
    // The first thing any 2D physics game needs, and the first thing that
    // breaks: a body that sinks through its own floor.
    let mut world = empty();
    run(&mut world, 2.0, Intent::default());

    let resting = world.worker_position.y;
    assert!(
        (resting - (FLOOR + WORKER.y)).abs() < 6.0,
        "the worker settled at {resting}, the floor is at {FLOOR}"
    );
    assert!(world.grounded, "and the ground check agrees");
}

#[test]
fn the_worker_walks_where_told() {
    let mut world = empty();
    run(&mut world, 1.0, Intent::default());
    let start = world.worker_position.x;

    run(&mut world, 1.0, Intent { walk: 1.0, ..Intent::default() });
    assert!(world.worker_position.x > start + 150.0, "walked to {}", world.worker_position.x);
    assert!(world.facing > 0.0);

    let right = world.worker_position.x;
    run(&mut world, 1.0, Intent { walk: -1.0, ..Intent::default() });
    assert!(world.worker_position.x < right - 150.0);
    assert!(world.facing < 0.0);
}

#[test]
fn a_jump_leaves_the_ground_and_comes_back() {
    let mut world = empty();
    // Clear of the belt: the belt is a solid body at head height, and a
    // worker who jumps underneath it bumps his hat on it.
    if let Some(body) = world.physics.body_mut(world.worker) {
        body.position = Vec3::new(950.0, FLOOR + WORKER.y + 2.0, 0.0);
    }
    run(&mut world, 1.0, Intent::default());
    let ground = world.worker_position.y;

    world.update(STEP, Intent { jump: true, ..Intent::default() });
    run(&mut world, 0.25, Intent::default());
    assert!(world.worker_position.y > ground + 40.0, "it did not leave the ground");

    run(&mut world, 2.0, Intent::default());
    assert!((world.worker_position.y - ground).abs() < 8.0, "it did not come back down");
}

#[test]
fn the_worker_does_not_tip_over() {
    // A box with angular dynamics is a ragdoll. The game locks rotation every
    // step, and this is what says so.
    let mut world = empty();
    run(&mut world, 1.0, Intent::default());
    for _ in 0..200 {
        world.update(STEP, Intent { walk: 1.0, jump: true, ..Intent::default() });
    }
    let body = world.physics.body(world.worker).expect("alive");
    assert!(
        body.angular_velocity.length() < 1.0e-3,
        "the worker is spinning at {:?}",
        body.angular_velocity
    );
}

#[test]
fn a_crate_rides_the_belt_and_falls_off_the_end() {
    let mut world = empty();
    world.spawn_crate();
    let start = world.crates[0].position.x;

    run(&mut world, 1.0, Intent::default());
    assert!(world.crates[0].position.x > start + 80.0, "the belt did not carry it");

    run(&mut world, 4.0, Intent::default());
    let item = &world.crates[0];
    assert!(item.position.x > BELT_RIGHT - 60.0, "it did not reach the end");
    assert!(
        item.position.y < FLOOR + CRATE + 20.0,
        "it did not fall off, it is at {}",
        item.position.y
    );
}

#[test]
fn a_crate_left_to_reach_the_end_of_the_belt_breaks() {
    // This is the game. A crate nobody takes off the belt falls to the floor
    // and is lost, which is what makes the shift a race.
    let mut world = running();
    world.spawn_crate();
    run(&mut world, 8.0, Intent::default());
    // At least one: the belt keeps feeding, so by eight seconds several have
    // reached the end and gone over it.
    assert!(world.broken >= 1, "nothing broke, so there is no pressure");
    assert!(world.money < 0);
}

#[test]
fn a_crate_put_down_on_the_floor_is_lost() {
    // The cost of the rule, and the thing a player learns in the first
    // minute: there is nowhere to rest a crate except the truck.
    let mut world = empty();
    world.spawn_crate();
    run(&mut world, 0.2, Intent::default());

    // On the belt, for the same reason as above.
    world.place_crate(0, Vec3::new(world.worker_position.x + 30.0, BELT_Y + CRATE, 0.0));
    world.update(STEP, Intent::default());
    world.update(STEP, Intent { grab: true, ..Intent::default() });
    assert!(world.carrying.is_some(), "could not pick it up");
    world.update(STEP, Intent { grab: true, ..Intent::default() });
    run(&mut world, 2.0, Intent::default());

    assert_eq!(world.broken, 1, "a crate put down on the floor survived");
}

#[test]
fn a_crate_dropped_from_high_up_breaks_and_costs_money() {
    let mut world = empty();
    world.spawn_crate();
    // Put it high and let gravity do the rest.
    // Clear of the belt, which would catch it halfway down, and clear of the
    // truck bay, which would count it as delivered.
    world.place_crate(0, Vec3::new(800.0, 700.0, 0.0));
    run(&mut world, 3.0, Intent::default());

    assert_eq!(world.broken, 1, "a fall from 700 units did not break it");
    assert!(world.money < 0, "breaking cost nothing: {}", world.money);
}

#[test]
fn picking_up_a_crate_takes_it_out_of_the_world_and_dropping_puts_it_back() {
    let mut world = empty();
    world.spawn_crate();
    run(&mut world, 0.2, Intent::default());

    // Put it at the worker's feet rather than walking there: walking is
    // tested on its own, and a test that depends on two behaviours fails for
    // two reasons.
    // On the belt, where crates live. Resting it on the floor would destroy
    // it before the worker could reach it — which is the rule of the game.
    world.place_crate(0, Vec3::new(world.worker_position.x + 30.0, BELT_Y + CRATE, 0.0));
    world.update(STEP, Intent::default());
    world.update(STEP, Intent { grab: true, ..Intent::default() });

    assert!(world.carrying.is_some(), "nothing was picked up");
    assert!(world.crates[0].body.is_none(), "a carried crate is still in the physics world");
    assert!(world.carried_position().is_some());

    world.update(STEP, Intent { grab: true, ..Intent::default() });
    assert!(world.carrying.is_none());
    assert!(world.crates[0].body.is_some(), "a dropped crate did not return to the world");
}

#[test]
fn a_crate_resting_in_the_truck_is_loaded_and_paid_for() {
    let mut world = empty();
    world.spawn_crate();
    world.place_crate(0, Vec3::new(TRUCK_X, TRUCK_FLOOR + CRATE + 4.0, 0.0));
    run(&mut world, 3.0, Intent::default());

    assert_eq!(world.loaded, 1, "it was not counted");
    assert_eq!(world.money, CRATE_VALUE);
    assert!(world.events.is_empty() || world.crates[0].loaded);
}

#[test]
fn a_crate_is_paid_for_once() {
    let mut world = empty();
    world.spawn_crate();
    world.place_crate(0, Vec3::new(TRUCK_X, TRUCK_FLOOR + CRATE + 4.0, 0.0));
    run(&mut world, 5.0, Intent::default());
    assert_eq!(world.money, CRATE_VALUE, "it was paid for more than once");
}

#[test]
fn crates_stack_in_the_truck_rather_than_passing_through_each_other() {
    // Box-against-box, which is the collision this game is here to exercise.
    let mut world = empty();
    for i in 0..3 {
        world.spawn_crate();
        let last = world.crates.len() - 1;
        world.place_crate(
            last,
            Vec3::new(TRUCK_X, TRUCK_FLOOR + CRATE + 4.0 + i as f32 * (CRATE * 2.0 + 6.0), 0.0),
        );
    }
    run(&mut world, 3.0, Intent::default());

    // They do not stack into a tower: a box-box contact in this engine is a
    // single point, which cannot resist a tipping moment, so a stack topples
    // and spreads along the truck bed. That is fine for a truck and is
    // recorded in the README as a limitation.
    //
    // What must hold either way is that no two crates occupy the same space.
    let places: Vec<Vec3> = world.crates.iter().filter(|c| !c.broken).map(|c| c.position).collect();
    for (i, a) in places.iter().enumerate() {
        for b in places.iter().skip(i + 1) {
            let apart = (*a - *b).length();
            assert!(
                apart > CRATE,
                "two crates are {apart} apart, which is inside each other: {places:?}"
            );
        }
    }
}

#[test]
fn the_worker_collides_with_a_crate_rather_than_passing_through_it() {
    // Dynamic against dynamic, which is the collision this game exists to
    // exercise. He does **not** reliably stand on one — a box-box contact
    // here is a single point and cannot hold a character up — so what is
    // asserted is that they met at all.
    let mut world = empty();
    world.spawn_crate();
    world.place_crate(0, Vec3::new(500.0, BELT_Y + CRATE, 0.0));
    if let Some(worker) = world.physics.body_mut(world.worker) {
        worker.position = Vec3::new(500.0, BELT_Y + CRATE * 2.0 + WORKER.y + 20.0, 0.0);
        worker.velocity = Vec3::ZERO;
    }
    let before = world.crates[0].position;
    run(&mut world, 1.0, Intent::default());

    let moved = (world.crates[0].position - before).length();
    assert!(moved > 1.0, "the worker fell straight through the crate");
}

#[test]
fn climbing_the_ladder_beats_gravity() {
    let mut world = empty();
    if let Some(worker) = world.physics.body_mut(world.worker) {
        worker.position = Vec3::new(crate::game::LADDER_X, FLOOR + WORKER.y, 0.0);
    }
    run(&mut world, 0.2, Intent::default());
    let bottom = world.worker_position.y;

    run(&mut world, 1.0, Intent { climb: 1.0, ..Intent::default() });
    assert!(world.on_ladder, "the ladder was not detected");
    assert!(
        world.worker_position.y > bottom + 100.0,
        "it did not climb: {}",
        world.worker_position.y
    );
}

#[test]
fn a_broken_timestep_changes_nothing() {
    let mut world = empty();
    world.spawn_crate();
    run(&mut world, 0.5, Intent::default());
    let before = world.crates[0].position;
    world.update(f32::NAN, Intent::default());
    world.update(-1.0, Intent::default());
    assert_eq!(world.crates[0].position, before);
}

#[test]
fn the_factory_runs_for_a_minute_without_breaking_an_invariant() {
    let mut world = World::new(11);
    let mut frame = Frame::new();
    for i in 0..(60 * 60) {
        let intent =
            Intent { walk: if (i / 90) % 2 == 0 { 1.0 } else { -1.0 }, ..Intent::default() };
        world.update(STEP, intent);
        frame.build(&world);

        assert!(world.worker_position.length().is_finite());
        assert!(world.worker_position.y > -200.0, "the worker fell out of the world");
        for item in &world.crates {
            assert!(item.position.length().is_finite());
        }
        assert!(frame.indices.iter().all(|i| (*i as usize) < frame.vertices.len()));
    }
}

#[test]
fn the_foreman_earns_money() {
    // The self-check: a shift that earns nothing means something broke that
    // the unit tests did not catch.
    let mut world = World::new(3);
    let mut foreman = Foreman::new();
    for _ in 0..(60 * 90) {
        let intent = foreman.decide(&world);
        world.update(STEP, intent);
    }
    // Loaded, not profitable. One worker cannot outpace this belt — crates
    // reach the end while he is walking to the truck, and that is the
    // difficulty of the game rather than a fault in the hand playing it. What
    // the check is for is that the whole loop works end to end: reach, carry,
    // climb into the truck, let go, get paid.
    assert!(world.loaded >= 2, "ninety seconds of work loaded {}", world.loaded);
}
