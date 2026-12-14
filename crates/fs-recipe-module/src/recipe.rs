//! A recipe.
//!
//! Pattern: Value Object (the kind `Recipe` of the module) - tells itself to scale: the caller says the servings it wants and gets a
//! scaled view; the rule of the math lives here, never in the caller (Tell, don't ask).

use crate::{
    IngredientLine, RecipeId, RecipeName, RecipeProblem, ScaledRecipe, ScalingRule, Servings,
    StepsRef,
};

/// A recipe as the store keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    id: RecipeId,
    name: RecipeName,
    servings: Servings,
    lines: Vec<IngredientLine>,
    steps: StepsRef,
}

impl Recipe {
    /// A recipe. Only a store (or the sample loader) makes one.
    #[must_use]
    pub fn kept(
        id: RecipeId,
        name: RecipeName,
        servings: Servings,
        lines: Vec<IngredientLine>,
        steps: StepsRef,
    ) -> Self {
        Self {
            id,
            name,
            servings,
            lines,
            steps,
        }
    }

    /// The identity.
    #[must_use]
    pub fn id(&self) -> &RecipeId {
        &self.id
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &RecipeName {
        &self.name
    }

    /// The servings it is written for.
    #[must_use]
    pub fn servings(&self) -> Servings {
        self.servings
    }

    /// The ingredient lines.
    #[must_use]
    pub fn lines(&self) -> &[IngredientLine] {
        &self.lines
    }

    /// The steps, by reference.
    #[must_use]
    pub fn steps(&self) -> &StepsRef {
        &self.steps
    }

    /// The recipe for `target` servings: every line scaled exactly, units as entered, cut once by `rule` where the result does not
    /// terminate.
    ///
    /// # Errors
    /// [`RecipeProblem::Math`] when an amount does not fit a decimal after scaling.
    pub fn scaled(
        &self,
        target: Servings,
        rule: &ScalingRule,
    ) -> Result<ScaledRecipe, RecipeProblem> {
        let factor = self.servings.factor_to(target);
        let lines = self
            .lines
            .iter()
            .map(|line| line.scaled(&factor, rule))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ScaledRecipe {
            id: self.id.clone(),
            name: self.name.clone(),
            from: self.servings,
            servings: target,
            lines,
            steps: self.steps.clone(),
        })
    }
}
