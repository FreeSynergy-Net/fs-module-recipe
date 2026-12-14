//! A recipe.
//!
//! Pattern: Value Object (the kind `Recipe` of the module) - tells itself to scale: the caller says the servings it wants and gets a
//! scaled view; the rule of the math lives here, never in the caller (Tell, don't ask).

use fs_kernel_types::{Prose, Quantity};

use crate::{
    IngredientLine, InstructionsRef, RecipeId, RecipeName, RecipeProblem, ScaledRecipe,
    ScalingRule, Servings,
};

/// A recipe as the store keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    id: RecipeId,
    name: RecipeName,
    description: Prose,
    yield_amount: Quantity,
    servings: Servings,
    lines: Vec<IngredientLine>,
    instructions: InstructionsRef,
}

impl Recipe {
    /// A recipe. Only a store (or the sample loader) makes one.
    ///
    /// # Errors
    /// [`RecipeProblem::NameEmpty`] for a description without a language; [`RecipeProblem::ServingsNotPositive`] when the yield is not
    /// a whole number of `{serving}` above zero.
    pub fn new(
        id: RecipeId,
        name: RecipeName,
        description: Prose,
        recipe_yield: Quantity,
        lines: Vec<IngredientLine>,
        instructions: InstructionsRef,
    ) -> Result<Self, RecipeProblem> {
        if description.is_empty() {
            return Err(RecipeProblem::NameEmpty);
        }
        let servings = Servings::from_yield(&recipe_yield)?;
        Ok(Self {
            id,
            name,
            description,
            yield_amount: recipe_yield,
            servings,
            lines,
            instructions,
        })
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

    /// What the recipe is, in every language it has (schema.org `description`).
    #[must_use]
    pub fn description(&self) -> &Prose {
        &self.description
    }

    /// The yield as a quantity of `{serving}` (schema.org `recipeYield`).
    #[must_use]
    pub fn recipe_yield(&self) -> &Quantity {
        &self.yield_amount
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

    /// The instructions, by reference.
    #[must_use]
    pub fn instructions(&self) -> &InstructionsRef {
        &self.instructions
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
            description: self.description.clone(),
            from: self.servings,
            servings: target,
            lines,
            instructions: self.instructions.clone(),
        })
    }
}
