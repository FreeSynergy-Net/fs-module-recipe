//! Why the module refuses a call or a value.
//!
//! Pattern: Value Object (a closed set of refusals, each with what the caller needs to say it).

use std::fmt;

use fs_kernel_types::{MathProblem, QuantityProblem, TypeProblem, UnitRef};

use crate::RecipeId;

/// A call or a value the module does not take.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecipeProblem {
    /// No recipe has this id.
    NotFound(RecipeId),
    /// A name (of a recipe or of an ingredient) is empty.
    NameEmpty,
    /// A number of servings that is zero, negative or no number.
    ServingsNotPositive,
    /// An amount that is zero or negative.
    AmountNotPositive,
    /// A reference to the steps that is empty, too long or has blanks.
    InstructionsRefBad,
    /// The unit is in no dimension of the module (so it cannot be scaled exactly).
    UnitNotListed(UnitRef),
    /// What the quantity types refuse.
    Quantity(QuantityProblem),
    /// What the exact numbers refuse (overflow).
    Math(MathProblem),
    /// A value that is of the wrong form (a name, a reference, a measure).
    Type(TypeProblem),
    /// Data (the dimensions, the scaling rule or the samples) that cannot be read; the text says where.
    Data(String),
    /// The store itself failed; nothing was changed.
    Unavailable(String),
}

impl From<QuantityProblem> for RecipeProblem {
    fn from(why: QuantityProblem) -> Self {
        Self::Quantity(why)
    }
}

impl From<MathProblem> for RecipeProblem {
    fn from(why: MathProblem) -> Self {
        Self::Math(why)
    }
}

impl From<TypeProblem> for RecipeProblem {
    fn from(why: TypeProblem) -> Self {
        Self::Type(why)
    }
}

impl fmt::Display for RecipeProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "no recipe {id}"),
            Self::NameEmpty => f.write_str("the name is empty"),
            Self::ServingsNotPositive => f.write_str("servings must be a whole number above zero"),
            Self::AmountNotPositive => f.write_str("an amount must be above zero"),
            Self::InstructionsRefBad => f.write_str("the reference to the steps is not valid"),
            Self::UnitNotListed(unit) => {
                write!(f, "the unit {} is in no dimension", unit.canonical())
            }
            Self::Quantity(why) => write!(f, "{why}"),
            Self::Math(why) => write!(f, "{why:?}"),
            Self::Type(why) => write!(f, "{why:?}"),
            Self::Data(why) => write!(f, "the data cannot be read: {why}"),
            Self::Unavailable(why) => write!(f, "the store failed: {why}"),
        }
    }
}

impl std::error::Error for RecipeProblem {}
