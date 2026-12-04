// Copyright (c) 2026 Infinity Simulations LLC.
// SPDX-License-Identifier: MIT

// All paths inside the macro bodies below are written `$crate::…` so they
// resolve at the call site; no top-level imports are needed here.

/// Export a [`System`](crate::modules::System) under the entry points the host
/// looks up by name.
///
/// With `physics = <name>`, also export a second, companion system called
/// `<name>` that carries the host's `_system_pre_sim_physics_update` and
/// `_system_post_sim_physics_update` callbacks and forwards them to the same
/// state, which must implement
/// [`PhysicsUpdate`](crate::modules::PhysicsUpdate). The companion needs its
/// own `[WASM_SYSTEM.N]` entry in `systems.cfg`, and `<name>` must differ from
/// the main system's name. It deliberately exports no update of its own.
///
/// ```ignore
/// infinity_rs::export_system!(
///     name = my_system,
///     state = MySystem,
///     ctor = MySystem::new(),
///     physics = my_system_physics,
/// );
/// ```
#[macro_export]
macro_rules! export_system {
    (name=$name:ident, state=$state:ty, ctor=$ctor:expr, physics=$physics:ident $(,)?) => {
        $crate::export_system!(name = $name, state = $state, ctor = $ctor);

        $crate::__paste::paste! {
            // The state belongs to the main system, whose own init and kill
            // create and drop it; the companion's have nothing to do.
            #[unsafe(no_mangle)]
            pub extern "C" fn [<$physics _system_init>](
                _ctx: $crate::sys::FsContext,
                _p_install: *mut $crate::sys::sSystemInstallData,
            ) -> bool {
                true
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<$physics _system_pre_sim_physics_update>](
                ctx: $crate::sys::FsContext,
                dt: f32,
            ) -> bool {
                // SAFETY: the host calls a module's callbacks on one thread and
                // never re-entrantly, so this is the only live borrow.
                unsafe {
                    let ctx = $crate::context::Context::from_raw(ctx);
                    [<$name _with>](|s| {
                        <$state as $crate::modules::PhysicsUpdate>::pre_physics_update(s, &ctx, dt)
                    })
                    .unwrap_or(true)
                }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<$physics _system_post_sim_physics_update>](
                ctx: $crate::sys::FsContext,
                dt: f32,
            ) -> bool {
                // SAFETY: as for the pre-physics callback.
                unsafe {
                    let ctx = $crate::context::Context::from_raw(ctx);
                    [<$name _with>](|s| {
                        <$state as $crate::modules::PhysicsUpdate>::post_physics_update(s, &ctx, dt)
                    })
                    .unwrap_or(true)
                }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<$physics _system_kill>](
                _ctx: $crate::sys::FsContext,
            ) -> bool {
                true
            }
        }
    };
    (name=$name:ident, state=$state:ty, ctor=$ctor:expr $(,)?) => {
        $crate::__paste::paste! {
            #[allow(non_upper_case_globals)]
            static mut [<$name _SYSTEM>]: ::core::option::Option<$state> = None;

            #[inline(always)]
            unsafe fn [<$name _with>]<R>(f: impl FnOnce(&mut $state) -> R) -> Option<R> {
                unsafe { [<$name _SYSTEM>].as_mut().map(f) }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<$name _system_init>](
                ctx: $crate::sys::FsContext,
                p_install: *mut $crate::sys::sSystemInstallData,
            ) -> bool {
                unsafe { [<$name _SYSTEM>] = Some($ctor); }
                unsafe {
                    let ctx = $crate::context::Context::from_raw(ctx);
                    let install = &mut *p_install;
                    [<$name _with>](|s| <$state as $crate::modules::System>::init(s, &ctx, install))
                        .unwrap_or(false)
                }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<$name _system_update>](
                ctx: $crate::sys::FsContext,
                dt: f32,
            ) -> bool {
                unsafe {
                    let ctx = $crate::context::Context::from_raw(ctx);
                    [<$name _with>](|s| <$state as $crate::modules::System>::update(s, &ctx, dt))
                        .unwrap_or(false)
                }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<$name _system_kill>](
                ctx: $crate::sys::FsContext,
            ) -> bool {
                unsafe {
                    let ctx = $crate::context::Context::from_raw(ctx);
                    let ok = [<$name _with>](|s| <$state as $crate::modules::System>::kill(s, &ctx))
                        .unwrap_or(false);
                    [<$name _SYSTEM>] = None;
                    ok
                }
            }
        }
    };
}

#[macro_export]
macro_rules! export_gauge {
    (name=$name:ident, state=$state:ty, ctor=$ctor:expr $(,)?) => {
        $crate::__paste::paste! {
            #[allow(non_upper_case_globals)]
            static mut [<$name _GAUGE>]: ::core::option::Option<$state> = None;

            #[inline(always)]
            unsafe fn [<$name _with>]<R>(f: impl FnOnce(&mut $state) -> R) -> Option<R> {
                unsafe { [<$name _GAUGE>].as_mut().map(f) }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<$name _gauge_init>](
                ctx: $crate::sys::FsContext,
                p_install: *mut $crate::sys::sGaugeInstallData,
            ) -> bool {
                unsafe { [<$name _GAUGE>] = Some($ctor); }
                unsafe {
                    let ctx = $crate::context::Context::from_raw(ctx);
                    let install = &mut *p_install;
                    [<$name _with>](|g| <$state as $crate::modules::Gauge>::init(g, &ctx, install))
                        .unwrap_or(false)
                }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<$name _gauge_update>](
                ctx: $crate::sys::FsContext,
                dt: f32,
            ) -> bool {
                unsafe {
                    let ctx = $crate::context::Context::from_raw(ctx);
                    [<$name _with>](|g| <$state as $crate::modules::Gauge>::update(g, &ctx, dt))
                        .unwrap_or(false)
                }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<$name _gauge_draw>](
                ctx: $crate::sys::FsContext,
                p_draw: *mut $crate::sys::sGaugeDrawData,
            ) -> bool {
                unsafe {
                    let ctx = $crate::context::Context::from_raw(ctx);
                    let draw = &mut *p_draw;
                    [<$name _with>](|g| <$state as $crate::modules::Gauge>::draw(g, &ctx, draw))
                        .unwrap_or(false)
                }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<$name _gauge_kill>](
                ctx: $crate::sys::FsContext,
            ) -> bool {
                unsafe {
                    let ctx = $crate::context::Context::from_raw(ctx);
                    let ok = [<$name _with>](|g| <$state as $crate::modules::Gauge>::kill(g, &ctx))
                        .unwrap_or(false);
                    [<$name _GAUGE>] = None;
                    ok
                }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn [<$name _gauge_mouse_handler>](
                ctx: $crate::sys::FsContext,
                x: f32,
                y: f32,
                flags: i32,
            ) {
                unsafe {
                    let ctx = $crate::context::Context::from_raw(ctx);
                    let _ = [<$name _with>](|g| <$state as $crate::modules::Gauge>::mouse(g, &ctx, x, y, flags));
                }
            }
        }
    };
}
