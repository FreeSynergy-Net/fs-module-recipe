//! The sample recipes, read from data.
//!
//! Pattern: Factory (from import data) - `data/samples.toml` is TOML; the loader turns each entry into a checked `Recipe` through the
//! dimensions of the module (the amounts become exact quantities). No recipe text is in code.

use std::collections::BTreeMap;

use fs_kernel_types::{BasicValue as _, Language, Line, Measure, MultilineText, Text};
use serde::Deserialize;

use crate::words::unreadable;
use crate::{
    IngredientLine, Recipe, RecipeId, RecipeName, RecipeProblem, Servings, StepsRef, Units,
};

const STANDARD: &str = include_str!("../data/samples.toml");

type Names = BTreeMap<String, String>;

#[derive(Deserialize)]
struct Raw {
    recipe: Vec<RawRecipe>,
    steps: Vec<RawSteps>,
}

#[derive(Deserialize)]
struct RawRecipe {
    id: String,
    name: Names,
    servings: u32,
    steps: String,
    lines: Vec<RawLine>,
}

#[derive(Deserialize)]
struct RawLine {
    name: Names,
    amount: String,
    note: Option<Names>,
}

#[derive(Deserialize)]
struct RawSteps {
    id: String,
    text: String,
}

/// The text of one steps document of the samples, for the loader that creates it in the document module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampleSteps {
    /// The reference the recipe holds.
    pub steps: StepsRef,
    /// The steps as `CommonMark`.
    pub text: MultilineText,
}

/// The sample recipes and the texts of their steps.
#[derive(Clone, Debug)]
pub struct Samples {
    /// The recipes, in the order of the file.
    pub recipes: Vec<Recipe>,
    /// The steps documents the recipes refer to.
    pub steps: Vec<SampleSteps>,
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
    Ok(Recipe::kept(
        RecipeId::read(&raw.id),
        RecipeName::new(line_of(&raw.name)?)?,
        Servings::new(raw.servings)?,
        lines,
        StepsRef::read(&raw.steps)?,
    ))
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
        let steps = raw
            .steps
            .iter()
            .map(|s| {
                Ok(SampleSteps {
                    steps: StepsRef::read(&s.id)?,
                    text: MultilineText::parse(&s.text)?,
                })
            })
            .collect::<Result<Vec<_>, RecipeProblem>>()?;
        Ok(Self { recipes, steps })
    }
}
