//! How many people a recipe feeds.
//!
//! Pattern: Value Object (parse, do not validate) - a number of servings is always a whole number above zero, so no scaling can divide
//! by zero and no caller checks it.

use std::num::NonZeroU32;

use fs_kernel_types::{Decimal, Exact, Measure, Quantity, UnitRef};

use crate::RecipeProblem;

/// The UCUM annotation unit of `recipeYield`: a count of servings (a standard annotation, equal only with itself).
pub const SERVING_UNIT: &str = "{serving}";

/// A non-zero count of servings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Servings(NonZeroU32);

impl Servings {
    /// `count` servings.
    ///
    /// # Errors
    /// [`RecipeProblem::ServingsNotPositive`] for zero.
    pub fn new(count: u32) -> Result<Self, RecipeProblem> {
        NonZeroU32::new(count)
            .map(Self)
            .ok_or(RecipeProblem::ServingsNotPositive)
    }

    /// Servings typed as text (a command argument): a whole number above zero.
    ///
    /// # Errors
    /// [`RecipeProblem::ServingsNotPositive`] for zero, a negative number or anything that is no whole number.
    pub fn parse(text: &str) -> Result<Self, RecipeProblem> {
        text.trim()
            .parse::<u32>()
            .map_err(|_| RecipeProblem::ServingsNotPositive)
            .and_then(Self::new)
    }

    /// The servings a `recipeYield` quantity says: a whole number above zero in the unit `{serving}`.
    ///
    /// # Errors
    /// [`RecipeProblem::ServingsNotPositive`] for any other unit, a fraction, zero or a negative number.
    pub fn from_yield(recipe_yield: &Quantity) -> Result<Self, RecipeProblem> {
        let measure = recipe_yield.measure();
        let serving =
            UnitRef::ucum(SERVING_UNIT).map_err(|_| RecipeProblem::ServingsNotPositive)?;
        let value = measure.value.normalized();
        if measure.unit != serving || value.scale() != 0 {
            return Err(RecipeProblem::ServingsNotPositive);
        }
        u32::try_from(value.mantissa())
            .map_err(|_| RecipeProblem::ServingsNotPositive)
            .and_then(Self::new)
    }

    /// These servings as the measure `recipeYield` holds: the count in the unit `{serving}`.
    ///
    /// # Panics
    /// Never: `{serving}` is a valid UCUM code.
    #[must_use]
    pub fn as_yield(self) -> Measure {
        Measure::new(
            Decimal::from_i64(i64::from(self.count())),
            UnitRef::ucum(SERVING_UNIT).expect("`{serving}` is a UCUM annotation"),
        )
    }

    /// The count, for the wire only.
    #[must_use]
    pub fn count(self) -> u32 {
        self.0.get()
    }

    /// The factor that turns a recipe for these servings into one for `target`: `target / self`, exact.
    pub(crate) fn factor_to(self, target: Self) -> Exact {
        Exact::ratio(i64::from(target.count()), i64::from(self.count()))
            .expect("a non-zero count is no zero denominator")
    }
}
