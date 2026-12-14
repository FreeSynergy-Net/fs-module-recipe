//! The port of the recipes: what the module needs from a store, and nothing about where the recipes live.
//!
//! Pattern: Repository - one async trait; the memory store (and, later, the object-model store) stand behind it. Scaling is told to the
//! recipe, never done by the store: the store only hands over the recipe and the rule. No create or edit yet (cards in the checklist).

use async_trait::async_trait;

use crate::{Recipe, RecipeId, RecipeProblem, ScaledRecipe, ScalingRule, Servings};

/// One page of a list: where it starts and how many at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageRequest {
    /// How many recipes to skip.
    pub skip: usize,
    /// How many to give at most.
    pub take: usize,
}

/// A page of recipes and how many there are in all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipePage {
    /// The recipes of the page, in the order they were made.
    pub items: Vec<Recipe>,
    /// All recipes of the store.
    pub total: usize,
}

/// The store of recipes. Every call is one unit.
#[async_trait]
pub trait Recipes: Send + Sync {
    /// One recipe.
    ///
    /// # Errors
    /// [`RecipeProblem::NotFound`].
    async fn get(&self, id: &RecipeId) -> Result<Recipe, RecipeProblem>;

    /// A page of recipes.
    ///
    /// # Errors
    /// What the store cannot read.
    async fn list(&self, page: PageRequest) -> Result<RecipePage, RecipeProblem>;

    /// The rounding rule this store scales with (data, from its settings).
    fn scaling(&self) -> &ScalingRule;

    /// The recipe for `target` servings (the recipe is told the servings and scales itself with the rule of the store).
    ///
    /// # Errors
    /// [`RecipeProblem::NotFound`], or [`RecipeProblem::Math`] when an amount does not fit after scaling.
    async fn scale(&self, id: &RecipeId, target: Servings) -> Result<ScaledRecipe, RecipeProblem> {
        self.get(id).await?.scaled(target, self.scaling())
    }
}
