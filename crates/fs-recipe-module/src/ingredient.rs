//! One line of the ingredients of a recipe.
//!
//! Pattern: Value Object - a name (a text object), the product it is (a reference, optional), an amount that is an exact quantity of
//! one dimension, and a note. The amount is always above zero (parse, do not validate).

use fs_kernel_types::{Exact, Line, Quantity, Reference};

use crate::{RecipeProblem, ScaledLine, ScalingRule};

/// An ingredient line: "250 g flour".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IngredientLine {
    name: Line,
    product: Option<Reference>,
    amount: Quantity,
    note: Option<Line>,
}

impl IngredientLine {
    /// A line.
    ///
    /// # Errors
    /// [`RecipeProblem::NameEmpty`] for a name without a language; [`RecipeProblem::AmountNotPositive`] for an amount of zero or below.
    pub fn new(
        name: Line,
        product: Option<Reference>,
        amount: Quantity,
        note: Option<Line>,
    ) -> Result<Self, RecipeProblem> {
        if name.is_empty() {
            return Err(RecipeProblem::NameEmpty);
        }
        let value = &amount.measure().value;
        if value.is_zero() || value.is_negative() {
            return Err(RecipeProblem::AmountNotPositive);
        }
        Ok(Self {
            name,
            product,
            amount,
            note,
        })
    }

    /// What the ingredient is called.
    #[must_use]
    pub fn name(&self) -> &Line {
        &self.name
    }

    /// The product of the resource module this line refers to, when it names one.
    #[must_use]
    pub fn product(&self) -> Option<&Reference> {
        self.product.as_ref()
    }

    /// How much, as entered.
    #[must_use]
    pub fn amount(&self) -> &Quantity {
        &self.amount
    }

    /// A word about it ("sifted").
    #[must_use]
    pub fn note(&self) -> Option<&Line> {
        self.note.as_ref()
    }

    /// The line for another number of servings: the amount times `factor`, kept by `rule`, the unit as entered.
    pub(crate) fn scaled(
        &self,
        factor: &Exact,
        rule: &ScalingRule,
    ) -> Result<ScaledLine, RecipeProblem> {
        let measure = self.amount.measure();
        let (value, cut) = rule.keep(&measure.value, self.amount.dimension(), factor)?;
        Ok(ScaledLine {
            name: self.name.clone(),
            product: self.product.clone(),
            amount: fs_kernel_types::Measure::new(value, measure.unit.clone()),
            note: self.note.clone(),
            rounded: cut,
        })
    }
}
