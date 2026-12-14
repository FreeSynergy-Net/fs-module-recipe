//! A recipe seen for other servings.
//!
//! Pattern: Value Object - what scaling hands out: the lines with their new amounts (units as entered) and whether a line was cut,
//! so a rounded amount is never shown as if it were exact.

use fs_kernel_types::{Line, Measure, Prose, Reference};

use crate::{InstructionsRef, RecipeId, RecipeName, Servings};

/// One line of a scaled recipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScaledLine {
    pub(crate) name: Line,
    pub(crate) product: Option<Reference>,
    pub(crate) amount: Measure,
    pub(crate) note: Option<Line>,
    pub(crate) rounded: bool,
}

impl ScaledLine {
    /// What the ingredient is called.
    #[must_use]
    pub fn name(&self) -> &Line {
        &self.name
    }

    /// The product this line refers to, when it names one.
    #[must_use]
    pub fn product(&self) -> Option<&Reference> {
        self.product.as_ref()
    }

    /// The new amount, in the unit the recipe entered.
    #[must_use]
    pub fn amount(&self) -> &Measure {
        &self.amount
    }

    /// The note of the line.
    #[must_use]
    pub fn note(&self) -> Option<&Line> {
        self.note.as_ref()
    }

    /// Whether the amount was cut (the exact result does not terminate, or it is a count of things).
    #[must_use]
    pub fn rounded(&self) -> bool {
        self.rounded
    }
}

/// A recipe for another number of servings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScaledRecipe {
    pub(crate) id: RecipeId,
    pub(crate) name: RecipeName,
    pub(crate) description: Prose,
    pub(crate) from: Servings,
    pub(crate) servings: Servings,
    pub(crate) lines: Vec<ScaledLine>,
    pub(crate) instructions: InstructionsRef,
}

impl ScaledRecipe {
    /// The recipe it was scaled from.
    #[must_use]
    pub fn id(&self) -> &RecipeId {
        &self.id
    }

    /// The name of the recipe.
    #[must_use]
    pub fn name(&self) -> &RecipeName {
        &self.name
    }

    /// What the recipe is.
    #[must_use]
    pub fn description(&self) -> &Prose {
        &self.description
    }

    /// The yield it is scaled to: the servings in the unit `{serving}` (`recipeYield`).
    #[must_use]
    pub fn recipe_yield(&self) -> Measure {
        self.servings.as_yield()
    }

    /// The servings the recipe was written for.
    #[must_use]
    pub fn from(&self) -> Servings {
        self.from
    }

    /// The servings it is scaled to.
    #[must_use]
    pub fn servings(&self) -> Servings {
        self.servings
    }

    /// The lines, in the order of the recipe.
    #[must_use]
    pub fn lines(&self) -> &[ScaledLine] {
        &self.lines
    }

    /// The instructions (the document holds them; the instructions do not change with the servings).
    #[must_use]
    pub fn instructions(&self) -> &InstructionsRef {
        &self.instructions
    }
}
