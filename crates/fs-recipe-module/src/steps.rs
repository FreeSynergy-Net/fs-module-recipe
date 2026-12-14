//! The steps of a recipe, held by reference.
//!
//! Pattern: Value Object (reference, never a copy) - the steps are a document of the document module; a recipe holds only the
//! reference to it, so the text lives once (define once, refer everywhere).

use std::fmt;

use crate::RecipeProblem;

/// The longest reference, in bytes.
pub const STEPS_REF_MAX: usize = 200;

/// The id of the document that holds the steps. Whether it exists is the document module's answer.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StepsRef(String);

impl StepsRef {
    /// The reference `text`, as the document module spells its ids.
    ///
    /// # Errors
    /// [`RecipeProblem::StepsRefBad`] for an empty reference, one with blanks or one longer than [`STEPS_REF_MAX`].
    pub fn read(text: &str) -> Result<Self, RecipeProblem> {
        if text.is_empty() || text.len() > STEPS_REF_MAX || text.chars().any(char::is_whitespace) {
            return Err(RecipeProblem::StepsRefBad);
        }
        Ok(Self(text.to_owned()))
    }

    /// The reference as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for StepsRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
