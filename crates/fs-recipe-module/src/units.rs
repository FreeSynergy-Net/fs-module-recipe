//! The dimensions and units a recipe counts in.
//!
//! Pattern: Registry (data) - the dimensions are read from `data/dimensions.toml`; the exact factors of the units come from the UCUM
//! table of fs-kernel-types. `admit` is the one way a measure typed in a recipe becomes an exact quantity (parse once at the edge).

use fs_kernel_types::{
    CheckedName as _, Dimension, DimensionName, Dimensions, Measure, Quantity, ScaleName, UcumCode,
    UcumTable,
};
use serde::Deserialize;

use crate::RecipeProblem;
use crate::words::{rounding, unreadable};

const STANDARD: &str = include_str!("../data/dimensions.toml");

#[derive(Deserialize)]
struct Raw {
    dimension: Vec<RawDimension>,
}

#[derive(Deserialize)]
struct RawDimension {
    name: String,
    scale: String,
    rounding: String,
    units: Vec<String>,
}

/// The dimensions of the module.
#[derive(Clone, Debug)]
pub struct Units {
    all: Dimensions,
}

impl Units {
    /// The dimensions that ship as data with the module.
    ///
    /// # Panics
    /// Never: the shipped file is read by the tests.
    #[must_use]
    pub fn standard() -> Self {
        Self::from_toml(STANDARD).expect("the shipped dimensions read")
    }

    /// Dimensions from TOML text.
    ///
    /// # Errors
    /// [`RecipeProblem::Data`] or [`RecipeProblem::Quantity`] when the text is no list of dimensions, a unit is not in the UCUM table
    /// or does not belong to the dimension named.
    pub fn from_toml(text: &str) -> Result<Self, RecipeProblem> {
        let raw: Raw = toml::from_str(text).map_err(|e| unreadable("dimensions", e))?;
        let mut all = Dimensions::new();
        for d in raw.dimension {
            let codes = d
                .units
                .iter()
                .map(|u| UcumCode::parse(u).map_err(RecipeProblem::from))
                .collect::<Result<Vec<_>, _>>()?;
            let dimension = Dimension::from_table(
                DimensionName::parse(&d.name)?,
                ScaleName::parse(&d.scale)?,
                rounding(&d.rounding)?,
                &codes,
                &UcumTable,
            )?;
            all.insert(dimension)?;
        }
        Ok(Self { all })
    }

    /// The measure as a quantity of the dimension its unit is listed in.
    ///
    /// # Errors
    /// [`RecipeProblem::UnitNotListed`] when no dimension lists the unit.
    pub fn admit(&self, measure: Measure) -> Result<Quantity, RecipeProblem> {
        let found = self
            .all
            .iter()
            .find(|d| d.factor(&measure.unit).is_some())
            .ok_or_else(|| RecipeProblem::UnitNotListed(measure.unit.clone()))?;
        Ok(found.admit(measure)?)
    }
}
