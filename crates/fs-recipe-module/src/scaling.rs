//! The one rounding rule of scaling a recipe.
//!
//! Pattern: Specification (data) - the rule is a value read from `data/scaling.toml`; a settings profile may hand in another. Nothing
//! in a command or a line decides how to round.

use fs_kernel_types::{CheckedName as _, Decimal, DimensionName, Exact, Rounding};
use serde::Deserialize;

use crate::RecipeProblem;
use crate::words::{rounding, unreadable};

const STANDARD: &str = include_str!("../data/scaling.toml");

#[derive(Deserialize)]
struct Raw {
    places: u8,
    rounding: String,
    whole_dimensions: Vec<String>,
    whole_rounding: String,
}

/// How a scaled amount is kept: exact where it terminates, else cut once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScalingRule {
    places: u8,
    rounding: Rounding,
    whole: Vec<DimensionName>,
    whole_rounding: Rounding,
}

impl ScalingRule {
    /// The rule that ships as data with the module.
    ///
    /// # Panics
    /// Never: the shipped file is read by the tests.
    #[must_use]
    pub fn standard() -> Self {
        Self::from_toml(STANDARD).expect("the shipped scaling rule reads")
    }

    /// A rule from TOML text.
    ///
    /// # Errors
    /// [`RecipeProblem::Data`] when the text is no rule, a word is unknown or the places are more than a decimal holds.
    pub fn from_toml(text: &str) -> Result<Self, RecipeProblem> {
        let raw: Raw = toml::from_str(text).map_err(|e| unreadable("scaling rule", e))?;
        if raw.places > Decimal::MAX_SCALE {
            return Err(unreadable(
                "scaling rule",
                "places are more than a decimal holds",
            ));
        }
        Ok(Self {
            places: raw.places,
            rounding: rounding(&raw.rounding)?,
            whole: raw
                .whole_dimensions
                .iter()
                .map(|d| DimensionName::parse(d).map_err(RecipeProblem::from))
                .collect::<Result<_, _>>()?,
            whole_rounding: rounding(&raw.whole_rounding)?,
        })
    }

    /// `value` times `factor`, kept by this rule; the flag says whether something was cut off.
    ///
    /// # Errors
    /// [`RecipeProblem::Math`] when the result does not fit a decimal.
    pub(crate) fn keep(
        &self,
        value: &Decimal,
        dimension: &DimensionName,
        factor: &Exact,
    ) -> Result<(Decimal, bool), RecipeProblem> {
        let exact = Exact::from_decimal(value).times(factor);
        if self.whole.contains(dimension) {
            let whole = exact.to_decimal(0, self.whole_rounding)?;
            let cut = Exact::from_decimal(&whole) != exact;
            return Ok((whole, cut));
        }
        for places in 0..=Decimal::MAX_SCALE {
            match exact.to_decimal(places, Rounding::Down) {
                Ok(held) if Exact::from_decimal(&held) == exact => return Ok((held, false)),
                Ok(_) => {}
                Err(_) => break,
            }
        }
        Ok((exact.to_decimal(self.places, self.rounding)?, true))
    }
}
