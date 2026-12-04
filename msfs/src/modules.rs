// Copyright (c) 2026 Infinity Simulations LLC.
// SPDX-License-Identifier: MIT

use crate::{
    context::Context,
    types::{GaugeDraw, GaugeInstall, SystemInstall},
};

pub trait System: 'static {
    fn init(&mut self, ctx: &Context, install: &SystemInstall) -> bool;
    fn update(&mut self, ctx: &Context, dt: f32) -> bool;
    fn kill(&mut self, ctx: &Context) -> bool;
}

/// The host's physics-edge callbacks, for a [`System`] exported with
/// `export_system!(…, physics = <name>)`.
///
/// Within one frame the host runs pre-physics, physics, post-physics, fixes the
/// camera's position, then runs RPN and finally [`System::update`]. Work that
/// must land in the frame being drawn (camera sets, animation vars) belongs
/// here rather than in `update`.
///
/// Neither callback is called while the system's state does not exist (before
/// its `init` or after its `kill`).
pub trait PhysicsUpdate: System {
    /// Called before the simulation steps its physics.
    fn pre_physics_update(&mut self, _ctx: &Context, _dt: f32) -> bool {
        true
    }

    /// Called after the simulation has stepped its physics, before the camera's
    /// position is fixed.
    ///
    /// `dt` has been observed to be the *previous* frame's time on this edge.
    fn post_physics_update(&mut self, _ctx: &Context, _dt: f32) -> bool {
        true
    }
}

pub trait Gauge: 'static {
    fn init(&mut self, ctx: &Context, install: &mut GaugeInstall) -> bool;
    fn update(&mut self, ctx: &Context, dt: f32) -> bool;
    fn draw(&mut self, ctx: &Context, draw: &mut GaugeDraw) -> bool;
    fn kill(&mut self, ctx: &Context) -> bool;

    fn mouse(&mut self, _ctx: &Context, _x: f32, _y: f32, _flags: i32) {}
}
