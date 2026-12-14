//! `fs-recipe-module`: what the module `recipe` knows about its kind `Recipe` (a `CreativeWork` with servings, ingredient lines as
//! exact quantities and its instructions as a document held by reference): the keys of its commands, the exact scaling of a recipe to
//! other servings, the port `Recipes` (list, get, scale) with a memory store, the sample recipes (data) and the conformance kit.
//! The service on top (forms, catalog, texts) takes its rules from here.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod commands;
mod ingredient;
mod instructions;
mod kind;
#[cfg(feature = "conformance")]
pub mod kit;
mod memory;
mod names;
mod problem;
mod recipe;
mod samples;
mod scaled;
mod scaling;
mod servings;
mod store;
mod units;
mod words;

pub use commands::RecipeCommands;
pub use ingredient::IngredientLine;
pub use instructions::InstructionsRef;
pub use kind::RecipeKind;
pub use memory::MemoryRecipes;
pub use names::{RecipeId, RecipeName};
pub use problem::RecipeProblem;
pub use recipe::Recipe;
pub use samples::{SAMPLE_SOURCE, SampleInstructions, Samples};
pub use scaled::{ScaledLine, ScaledRecipe};
pub use scaling::ScalingRule;
pub use servings::{SERVING_UNIT, Servings};
pub use store::{PageRequest, RecipePage, Recipes};
pub use units::Units;
