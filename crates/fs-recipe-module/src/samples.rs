//! The sample recipes, read from data.
//!
//! Pattern: Factory (from import data) - `data/samples.toml` is TOML; the loader turns each entry into a checked `Recipe` through the
//! dimensions of the module (the amounts become exact quantities). No recipe text is in code.

use std::collections::BTreeMap;

use fs_kernel_types::{BasicValue as _, Language, Line, Measure, MultilineText, Prose, Text};
use serde::Deserialize;

use crate::words::unreadable;
use crate::{IngredientLine, InstructionsRef, Recipe, RecipeId, RecipeName, RecipeProblem, Units};

/// The fixed id of the sample set: the programs point to it and ship no copy of their own.
pub const SAMPLE_SOURCE: &str = "recipe.sample";

const STANDARD: &str = include_str!("../data/samples.toml");

type Names = BTreeMap<String, String>;

#[derive(Deserialize)]
struct Raw {
    source: String,
    recipe: Vec<RawRecipe>,
    instructions: Vec<RawInstructions>,
}

#[derive(Deserialize)]
struct RawRecipe {
    id: String,
    name: Names,
    description: Names,
    #[serde(rename = "recipeYield")]
    recipe_yield: String,
    #[serde(rename = "recipeInstructions")]
    instructions: String,
    #[serde(rename = "recipeIngredient")]
    lines: Vec<RawLine>,
}

#[derive(Deserialize)]
struct RawLine {
    name: Names,
    amount: String,
    note: Option<Names>,
}

#[derive(Deserialize)]
struct RawInstructions {
    id: String,
    text: String,
}

/// The text of one instructions document of the samples, for the loader that creates it in the document module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampleInstructions {
    /// The reference the recipe holds.
    pub instructions: InstructionsRef,
    /// The instructions as `CommonMark`.
    pub text: MultilineText,
}

/// The sample recipes and the texts of their instructions.
#[derive(Clone, Debug)]
pub struct Samples {
    /// The source id of the set (`recipe.sample` for the shipped one).
    pub source: String,
    /// The recipes, in the order of the file.
    pub recipes: Vec<Recipe>,
    /// The instructions documents the recipes refer to.
    pub instructions: Vec<SampleInstructions>,
}

fn prose_of(names: &Names) -> Result<Prose, RecipeProblem> {
    let mut prose = Prose::default();
    for (language, text) in names {
        prose.set(
            Some(Language::parse(language)?),
            MultilineText::parse(text)?,
        );
    }
    Ok(prose)
}

fn line_of(names: &Names) -> Result<Line, RecipeProblem> {
    let mut line = Line::default();
    for (language, text) in names {
        line.set(Some(Language::parse(language)?), Text::parse(text)?);
    }
    Ok(line)
}

fn recipe_of(raw: &RawRecipe, units: &Units) -> Result<Recipe, RecipeProblem> {
    let lines = raw
        .lines
        .iter()
        .map(|l| {
            IngredientLine::new(
                line_of(&l.name)?,
                None,
                units.admit(Measure::parse(&l.amount)?)?,
                l.note.as_ref().map(line_of).transpose()?,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    Recipe::new(
        RecipeId::read(&raw.id),
        RecipeName::new(line_of(&raw.name)?)?,
        prose_of(&raw.description)?,
        units.admit(Measure::parse(&raw.recipe_yield)?)?,
        lines,
        InstructionsRef::read(&raw.instructions)?,
    )
}

impl Samples {
    /// The samples that ship as data with the module.
    ///
    /// # Panics
    /// Never: the shipped file is read by the tests.
    #[must_use]
    pub fn standard(units: &Units) -> Self {
        Self::from_toml(STANDARD, units).expect("the shipped samples read")
    }

    /// Samples from TOML text.
    ///
    /// # Errors
    /// [`RecipeProblem::Data`] for text that is no list of recipes, or the problem of the first entry that is no recipe.
    pub fn from_toml(text: &str, units: &Units) -> Result<Self, RecipeProblem> {
        let raw: Raw = toml::from_str(text).map_err(|e| unreadable("samples", e))?;
        let recipes = raw
            .recipe
            .iter()
            .map(|r| recipe_of(r, units))
            .collect::<Result<Vec<_>, _>>()?;
        let instructions = raw
            .instructions
            .iter()
            .map(|s| {
                Ok(SampleInstructions {
                    instructions: InstructionsRef::read(&s.id)?,
                    text: MultilineText::parse(&s.text)?,
                })
            })
            .collect::<Result<Vec<_>, RecipeProblem>>()?;
        Ok(Self {
            source: raw.source,
            recipes,
            instructions,
        })
    }
}
