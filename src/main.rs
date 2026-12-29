// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Maifee Ul Asad
//
// Author: Maifee Ul Asad

//! Worker 2D — a factory floor, and a test of the engine's physics in a plane.
//!
//! Crates ride a belt, fall off the end, and have to reach the truck before
//! they break. The worker walks, climbs and carries. All of it is
//! [`mua_physics`] with z pinned to zero.
//!
//! ```text
//! make run     work the shift
//! make demo    it works the shift itself, for a screenshot
//! make test    the rules and the physics, without a window
//! ```

mod draw;
mod game;
mod worker;

use std::process::ExitCode;

use draw::Frame;
use game::{Intent, World, HEIGHT, WIDTH};
use mua_app::{App, AppConfig, AppError, Context, Game, RenderContext};
use mua_math::{Mat4, Vec2};
use mua_platform::Key;
use mua_rhi::{CullMode, DrawCall, Viewport};
use mua_sprite::{Font, SpriteBatch};
use worker::Foreman;

/// The game and everything it needs to show itself.
struct Shift {
    world: World,
    frame: Frame,
    batch: SpriteBatch,
    font: Font,
    /// Plays the shift by itself, for `make demo` and the self-check.
    foreman: Option<Foreman>,
}

impl Shift {
    fn new() -> Self {
        Self {
            world: World::new(0x_0001_2345),
            frame: Frame::new(),
            batch: SpriteBatch::with_capacity(256),
            font: Font::built_in(),
            foreman: None,
        }
    }

    fn with_foreman(mut self) -> Self {
        self.foreman = Some(Foreman::new());
        self
    }

    /// Reads the keyboard.
    fn intent(ctx: &Context<'_>) -> Intent {
        Intent {
            walk: ctx.input.axis(Key::A, Key::D),
            climb: ctx.input.axis(Key::S, Key::W),
            jump: ctx.input.pressed(Key::Space),
            grab: ctx.input.pressed(Key::E),
        }
    }

    /// The money, the tally and the controls.
    fn hud(&mut self, width: u32, height: u32) {
        self.batch.clear();
        let (scale, offset) = draw::fit(width, height);
        let at = |x: f32, y: f32| Vec2::new(offset.x + x * scale, offset.y + y * scale);
        let size = 2.0 * scale;

        let money = format!("$ {}", self.world.money);
        let top = at(24.0, 20.0);
        let colour = if self.world.money < 0 { [235, 80, 80, 255] } else { [120, 230, 140, 255] };
        self.batch.text(&self.font, &money, top.x, top.y, size, colour);

        let tally = format!("LOADED {}   BROKEN {}", self.world.loaded, self.world.broken);
        let second = at(24.0, 52.0);
        self.batch.text(&self.font, &tally, second.x, second.y, size, [180, 190, 210, 255]);

        let keys = "A/D WALK   W/S LADDER   SPACE JUMP   E PICK UP / DROP";
        let (w, _) = self.font.measure(keys, size);
        let bottom = at(WIDTH * 0.5, HEIGHT - 34.0);
        self.batch.text(&self.font, keys, bottom.x - w * 0.5, bottom.y, size, [110, 120, 140, 255]);
    }

    /// Game units onto the window, y up, letterboxed.
    fn camera(width: u32, height: u32) -> Mat4 {
        let (scale, offset) = draw::fit(width, height);
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        Mat4::orthographic_rh(
            -offset.x / scale,
            (w - offset.x) / scale,
            HEIGHT - (h - offset.y) / scale,
            HEIGHT + offset.y / scale,
            -1.0,
            1.0,
        )
    }
}

impl Game for Shift {
    fn update(&mut self, ctx: &mut Context<'_>) {
        if ctx.input.pressed(Key::Escape) {
            ctx.quit();
        }
        let intent = if let Some(foreman) = &mut self.foreman {
            foreman.decide(&self.world)
        } else {
            Self::intent(ctx)
        };
        self.world.update(ctx.dt, intent);
    }

    fn render(&mut self, ctx: &mut RenderContext<'_>) {
        let (width, height) = ctx.size;
        self.frame.build(&self.world);

        if !self.frame.indices.is_empty() {
            let _ = ctx.device.draw_overlay(
                width,
                height,
                &DrawCall {
                    vertices: &self.frame.vertices,
                    indices: &self.frame.indices,
                    viewport: Viewport::full(width, height),
                    cull: CullMode::None,
                },
                &Self::camera(width, height),
            );
        }

        self.hud(width, height);
        ctx.batch.append(&self.batch);
    }
}

fn main() -> ExitCode {
    let frames: Option<u64> = std::env::var("MUA_WORKER_FRAMES").ok().and_then(|v| v.parse().ok());
    let demo = std::env::var("MUA_WORKER_DEMO").map_or(frames.is_some(), |v| v != "0");

    let app = match App::new(AppConfig {
        title: "Worker 2D — MUA Engine",
        width: 1280,
        height: 720,
        max_frames: frames,
        clear: [0.07, 0.08, 0.11, 1.0],
        ..AppConfig::default()
    }) {
        Ok(app) => app,
        Err(AppError::NoDisplay) => {
            eprintln!("Worker 2D needs a display. Run `make test` for the rules instead.");
            return ExitCode::FAILURE;
        }
        Err(e) => {
            eprintln!("could not start: {e}");
            return ExitCode::FAILURE;
        }
    };

    println!("Worker 2D");
    println!("  crates off the belt, into the truck. do not drop them.");

    let shift = if demo { Shift::new().with_foreman() } else { Shift::new() };
    match app.run(shift) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("\n{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
