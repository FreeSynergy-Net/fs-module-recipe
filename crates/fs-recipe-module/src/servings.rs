//! How many people a recipe feeds.
//!
//! Pattern: Value Object (parse, do not validate) - a number of servings is always a whole number above zero, so no scaling can divide
//! by zero and no caller checks it.

use std::num::NonZeroU32;

use fs_kernel_types::Exact;

use crate::RecipeProblem;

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
