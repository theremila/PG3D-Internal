// Portable regression tests. Run without Windows/Unity:
// rustc --edition=2024 --test tests/pure.rs -o /tmp/pg3d-tests && /tmp/pg3d-tests
#![allow(dead_code, unused_imports)]
#[path = "../src/features/air_strafer/mod.rs"]
mod air_strafer;
#[path = "../src/features/auto_fire.rs"]
mod auto_fire;
#[path = "../src/game/prediction.rs"]
mod prediction;
#[path = "../src/unity/mod.rs"]
mod unity;
#[path = "../src/features/view_model.rs"]
mod view_model;
