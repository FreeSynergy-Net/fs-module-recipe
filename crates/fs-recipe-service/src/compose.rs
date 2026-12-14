//! The ONE way the recipe module comes into being: from the start value of the shell.
//!
//! Pattern: Factory Method - the owner (ready, never asked for here) and who on a connection is a person come from the composition
//! root; no owner makes no module. The recipes are the memory store seeded with the sample recipes (data); the store over the object
//! model replaces it (a card in CHECKLIST.md), no other file changes.

use std::io;

use fs_kernel_rights::OwnerOnly;
use fs_kernel_types::PersonRef;
use fs_recipe_module::{MemoryRecipes, Recipes, Samples, ScalingRule, Units};
use fs_rpc::{Ports, Start};

use crate::core::RecipeCore;
use crate::limits::Limits;
use crate::service::RecipeService;

/// The name in front of every line of the module.
pub(crate) const NAME: &str = "fs-recipe-service";

/// The module over the sample recipes. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// The start value has no owner (nothing is made then).
pub fn build(start: &Start) -> io::Result<RecipeService<MemoryRecipes>> {
    let me = start
        .owner()
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the start value has no owner"))?;
    let ports = start.ports()?;
    let recipes = MemoryRecipes::seeded(
        Samples::standard(&Units::standard()).recipes,
        ScalingRule::standard(),
    );
    Ok(build_over(recipes, me, ports, Limits::standard()))
}

/// The module over a store of recipes (the memory store of a test, or later the object store) behind the door, with the rules of `me`.
#[must_use]
pub fn build_over<R: Recipes + 'static>(
    recipes: R,
    me: PersonRef,
    ports: Ports,
    limits: Limits,
) -> RecipeService<R> {
    let core = RecipeCore::new(recipes, limits, Box::new(OwnerOnly::new(me)));
    RecipeService::guarding(core, ports, |why| {
        eprintln!("{NAME}: connection dropped, the system did not say who it is: {why:?}");
    })
}
