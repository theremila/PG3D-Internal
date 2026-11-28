# Architecture

The composition layer is `hook`. Dependencies point downward:

```text
hook -> features -> ui -> game -> sdk -> il2cpp -> memory
                              \                  
                               -> core / unity
```

The arrows describe the allowed direction, not a requirement to depend on every
intermediate layer. `tests/architecture.rs` rejects upward crate dependencies.
`ui` receives its unload action as a callback; it releases the config lock before
calling it. Features publish aim intent and consume snapshots through `game`,
without importing hooks.

## Modules

- `hook/gameplay`: installation and original callbacks, player updates, movement,
  weapon updates, raycasts, camera/animation callbacks, temporary aim camera pose.
- `game/commands.rs`: synchronized render-thread intent for game-thread consumers.
- `game/snapshots.rs`: synchronized entity snapshots; game hooks write, render
  consumers read. `state.rs` owns tracking and snapshot construction.
- `features/third_person`: a phase coordinator, scene discovery, visibility and
  restoration, locomotion sampling, pose offsets, weapon rendering, camera orbit,
  and diagnostics. Scene discovery returns one frame-local `Scene`.
- `sdk/player`, `sdk/unity`, `sdk/weapon`: immutable resolved bindings and operations
  grouped by capability. Native signatures and field resolution stay in their
  module's `mod.rs`; leaf modules implement operations against those bindings.
- `sdk/weapon_visual`: draw submission and retained visual resources. `DrawContext`
  carries the socket mapping, camera, and light-probe anchor. Features cannot
  mutate the GC-handle maps inside `VisualResources`.
- `unity`: vectors, quaternions, matrices, ABI value types, and pure math tests.
- `core/config`: schemas grouped by feature, shared settings root, and persistence. The existing
  JSON contract and default values are preserved.

## Thread and resource contracts

Resolved metadata is shared read-only. Unity object invocations, mesh baking,
pose mutation, and resource retirement require the game thread. A `Scene` contains
borrowed identities valid for its current update; it does not root native objects.
The render thread consumes snapshots and publishes commands through `RwLock`s.

`ThirdPerson` owns `VisualResources` for its current model and equipped weapon.
It explicitly clears retained meshes and property blocks on model replacement,
weapon changes, and disabling thirdperson. Clearing destroys native resources and
releases GC handles. `Drop` must not invoke Unity from an arbitrary teardown thread.
Native hook removal and live-game teardown still need runtime validation.

## Verification

Run `./scripts/check.sh` from any directory. It runs formatting, portable behavior
and dependency tests, Clippy with warnings denied, and the Windows release build.
It requires Rust and `cargo-xwin`. The portable suites use the actual source modules
and do not require Unity or Windows.

The suites cannot verify hook ordering in the running game, GPU rendering, or
native object lifetimes during scene transitions. Smoke-test DLL injection,
thirdperson toggling, weapon switching, and normal shooting after native changes.
