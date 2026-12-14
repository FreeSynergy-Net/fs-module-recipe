//! The recipes in memory.
//!
//! Pattern: Repository (in memory) - the first store and the one the tests use; it makes the same promises as any other.

use async_trait::async_trait;

use crate::{PageRequest, Recipe, RecipeId, RecipePage, RecipeProblem, Recipes, ScalingRule};

/// Recipes in a `Vec`, in the order they were given (the sample loader seeds it).
#[derive(Debug)]
pub struct MemoryRecipes {
    all: Vec<Recipe>,
    rule: ScalingRule,
}

impl MemoryRecipes {
    /// A store holding `recipes`, scaling with `rule`.
    #[must_use]
    pub fn seeded(recipes: Vec<Recipe>, rule: ScalingRule) -> Self {
        Self { all: recipes, rule }
    }
}

#[async_trait]
impl Recipes for MemoryRecipes {
    async fn get(&self, id: &RecipeId) -> Result<Recipe, RecipeProblem> {
        self.all
            .iter()
            .find(|r| r.id() == id)
            .cloned()
            .ok_or_else(|| RecipeProblem::NotFound(id.clone()))
    }

    async fn list(&self, page: PageRequest) -> Result<RecipePage, RecipeProblem> {
        Ok(RecipePage {
            items: self
                .all
                .iter()
                .skip(page.skip)
                .take(page.take)
                .cloned()
                .collect(),
            total: self.all.len(),
        })
    }

    fn scaling(&self) -> &ScalingRule {
        &self.rule
    }
}
