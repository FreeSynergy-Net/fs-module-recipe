//! The memory store passes the conformance kit of the port `Recipes`.
//!
//! Pattern: Conformance test - the kit is the specification, the store is the subject.

use fs_recipe_module::{MemoryRecipes, ScalingRule, kit};

#[tokio::test(flavor = "current_thread")]
async fn the_memory_store_meets_every_row() {
    kit::run(|seed| async { MemoryRecipes::seeded(seed, ScalingRule::standard()) }).await;
}
