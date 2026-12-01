#![allow(dead_code, unused_imports)]
extern crate pg3d_math as unity;
#[path = "../../src/features/auto_fire.rs"]
mod auto_fire;
#[path = "../../src/core/damage.rs"]
mod damage;
#[path = "../../src/game/prediction.rs"]
mod prediction;
#[path = "../../src/core/raycast.rs"]
mod raycast;

#[path = "../../src/features/aim/geometry.rs"]
mod geometry;

#[path = "two_shot.rs"]
mod two_shot;

#[path = "../../src/core/double_tap.rs"]
mod double_tap;
#[path = "double_tap.rs"]
mod double_tap_tests;
