// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Maifee Ul Asad
//
// Author: Maifee Ul Asad

//! The factory, drawn as boxes.
//!
//! Generated, like everything else in these examples: a crate is a square with
//! an inset, a worker is five rectangles, the belt is a row of moving teeth.
//! No files, so a clone runs.

use mua_math::{Vec2, Vec3};
use mua_rhi::Vertex;

use crate::game::{
    World, BELT_LEFT, BELT_RIGHT, BELT_Y, CRATE, FLOOR, HEIGHT, LADDER_HALF, LADDER_X, TRUCK_FLOOR,
    TRUCK_HALF, TRUCK_X, WALKWAY_Y, WIDTH, WORKER,
};

/// Crate colours.
const CRATES: [[u8; 4]; 3] = [[196, 140, 72, 255], [172, 120, 60, 255], [210, 158, 92, 255]];

/// Geometry for one frame.
#[derive(Default)]
pub struct Frame {
    /// Vertices, in game units with y up.
    pub vertices: Vec<Vertex>,
    /// Triangle indices.
    pub indices: Vec<u32>,
    /// Seconds of belt motion, for the teeth.
    belt_phase: f32,
}

impl Frame {
    /// An empty frame.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an axis-aligned box given its centre and half-extents.
    fn box_at(&mut self, centre: Vec2, half: Vec2, colour: [u8; 4]) {
        self.rect(centre.x - half.x, centre.y - half.y, half.x * 2.0, half.y * 2.0, colour);
    }

    /// Adds a rectangle from its lower-left corner.
    fn rect(&mut self, x: f32, y: f32, width: f32, height: f32, colour: [u8; 4]) {
        let base = self.vertices.len() as u32;
        for (px, py) in [(x, y), (x + width, y), (x + width, y + height), (x, y + height)] {
            self.vertices.push(Vertex {
                position: Vec3::new(px, py, 0.0),
                normal: Vec3::Z,
                uv: Vec2::new(0.0, 0.0),
                color: colour,
            });
        }
        self.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Builds the whole factory.
    pub fn build(&mut self, world: &World) {
        self.vertices.clear();
        self.indices.clear();
        self.belt_phase = (self.belt_phase + 0.016) % 1.0;

        self.backdrop();
        self.belt();
        self.ladder();
        self.truck();

        for item in &world.crates {
            if item.carried {
                continue;
            }
            let colour = CRATES[item.tint % CRATES.len()];
            if item.broken {
                // Pieces, falling apart and fading.
                let spread = item.broken_age * 90.0;
                let fade = (1.0 - item.broken_age / 1.5).clamp(0.0, 1.0);
                let faded = [colour[0], colour[1], colour[2], (255.0 * fade) as u8];
                for side in [-1.0_f32, 1.0] {
                    self.box_at(
                        Vec2::new(item.position.x + side * spread, item.position.y - spread * 0.4),
                        Vec2::new(CRATE * 0.45, CRATE * 0.45),
                        faded,
                    );
                }
                continue;
            }
            self.crate_at(Vec2::new(item.position.x, item.position.y), colour, item.loaded);
        }

        if let Some(at) = world.carried_position() {
            self.crate_at(Vec2::new(at.x, at.y), CRATES[0], false);
        }
        self.worker(world);
    }

    /// Floor and the walkway above it.
    fn backdrop(&mut self) {
        self.rect(0.0, 0.0, WIDTH, FLOOR, [38, 40, 52, 255]);
        self.rect(0.0, FLOOR - 6.0, WIDTH, 6.0, [58, 62, 78, 255]);
        // The walkway, matching the static body in the physics world.
        self.box_at(
            Vec2::new(WIDTH * 0.5 - 120.0, WALKWAY_Y),
            Vec2::new(260.0, 12.0),
            [64, 68, 86, 255],
        );
    }

    /// The conveyor, with teeth that move so it reads as running.
    fn belt(&mut self) {
        let length = BELT_RIGHT - BELT_LEFT;
        self.rect(BELT_LEFT, BELT_Y - 16.0, length, 16.0, [52, 56, 70, 255]);
        self.rect(BELT_LEFT, BELT_Y - 2.0, length, 4.0, [86, 92, 112, 255]);

        let spacing = 40.0;
        let offset = self.belt_phase * spacing;
        let mut x = BELT_LEFT + offset;
        while x < BELT_RIGHT - 8.0 {
            self.rect(x, BELT_Y - 14.0, 8.0, 10.0, [96, 104, 128, 255]);
            x += spacing;
        }
    }

    /// A ladder from the floor to the walkway.
    fn ladder(&mut self) {
        for side in [-1.0_f32, 1.0] {
            self.rect(
                LADDER_X + side * LADDER_HALF - 3.0,
                FLOOR,
                6.0,
                WALKWAY_Y - FLOOR,
                [120, 96, 60, 255],
            );
        }
        let mut y = FLOOR + 14.0;
        while y < WALKWAY_Y {
            self.rect(LADDER_X - LADDER_HALF, y, LADDER_HALF * 2.0, 5.0, [142, 114, 72, 255]);
            y += 28.0;
        }
    }

    /// The truck: a bed, a tailgate and a cab.
    fn truck(&mut self) {
        self.box_at(
            Vec2::new(TRUCK_X, TRUCK_FLOOR - 12.0),
            Vec2::new(TRUCK_HALF, 12.0),
            [70, 78, 96, 255],
        );
        self.box_at(
            Vec2::new(TRUCK_X + TRUCK_HALF, TRUCK_FLOOR + 50.0),
            Vec2::new(10.0, 60.0),
            [84, 92, 112, 255],
        );
        // The loading side is open, so nothing is drawn there either.
        // A cab, so it reads as a truck rather than a crate.
        self.rect(TRUCK_X + TRUCK_HALF + 12.0, FLOOR, 110.0, 120.0, [58, 110, 150, 255]);
        self.rect(TRUCK_X + TRUCK_HALF + 28.0, FLOOR + 72.0, 70.0, 36.0, [120, 180, 220, 255]);
        for wheel in [TRUCK_X - 60.0, TRUCK_X + 60.0, TRUCK_X + TRUCK_HALF + 70.0] {
            self.rect(wheel - 18.0, FLOOR - 16.0, 36.0, 32.0, [28, 30, 38, 255]);
        }
    }

    /// One crate.
    fn crate_at(&mut self, centre: Vec2, colour: [u8; 4], loaded: bool) {
        self.box_at(centre, Vec2::new(CRATE, CRATE), colour);
        let inner = [
            colour[0].saturating_sub(50),
            colour[1].saturating_sub(40),
            colour[2].saturating_sub(20),
            255,
        ];
        self.box_at(centre, Vec2::new(CRATE * 0.62, CRATE * 0.18), inner);
        if loaded {
            // A tick, so a counted crate is visibly counted.
            self.box_at(centre, Vec2::new(CRATE * 0.18, CRATE * 0.62), [120, 230, 140, 255]);
        }
    }

    /// The worker: a body, a head, two legs and the arm that carries.
    fn worker(&mut self, world: &World) {
        let at = Vec2::new(world.worker_position.x, world.worker_position.y);
        let carrying = world.carrying.is_some();

        self.box_at(
            Vec2::new(at.x, at.y - 6.0),
            Vec2::new(WORKER.x, WORKER.y - 12.0),
            [70, 120, 200, 255],
        );
        self.box_at(
            Vec2::new(at.x, at.y + WORKER.y - 10.0),
            Vec2::new(12.0, 12.0),
            [226, 186, 150, 255],
        );
        // A hard hat, because this is a factory.
        self.rect(at.x - 14.0, at.y + WORKER.y - 2.0, 28.0, 8.0, [240, 200, 60, 255]);

        let leg = if world.grounded { 10.0 } else { 6.0 };
        for side in [-1.0_f32, 1.0] {
            self.rect(at.x + side * 9.0 - 5.0, at.y - WORKER.y, 10.0, leg, [40, 46, 62, 255]);
        }
        // The arm reaches up when carrying, which is the only animation here.
        let arm_y = if carrying { at.y + 10.0 } else { at.y - 4.0 };
        self.rect(at.x + world.facing * 14.0 - 5.0, arm_y, 10.0, 18.0, [226, 186, 150, 255]);
    }
}

/// The scale and letterbox offset for a window of this size.
pub fn fit(width: u32, height: u32) -> (f32, Vec2) {
    let w = width.max(1) as f32;
    let h = height.max(1) as f32;
    let scale = (w / WIDTH).min(h / HEIGHT);
    (scale, Vec2::new((w - WIDTH * scale) * 0.5, (h - HEIGHT * scale) * 0.5))
}
