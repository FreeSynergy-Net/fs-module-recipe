//! The id and the name of a recipe.
//!
//! Pattern: Value Object - each is checked where it is made (parse, do not validate) and never handed out as a bare text. The name is
//! a text object (all languages inside), never one string.

use std::fmt;

use fs_kernel_types::{BasicValue, Language, LanguageChain, Line, Text};

use crate::RecipeProblem;

/// The identity of a recipe: a text the store (or the sample data) made, never chosen by a caller of the module.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RecipeId(String);

impl RecipeId {
    /// An id read from outside (a command argument, the sample data); whether a recipe of that id exists is the store's answer.
    #[must_use]
    pub fn read(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RecipeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The name of a recipe: a text in one or more languages, never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeName(Line);

impl RecipeName {
    /// The name given as a text object.
    ///
    /// # Errors
    /// [`RecipeProblem::NameEmpty`] when the text object holds no language.
    pub fn new(line: Line) -> Result<Self, RecipeProblem> {
        if line.is_empty() {
            return Err(RecipeProblem::NameEmpty);
        }
        Ok(Self(line))
    }

    /// A name in one language.
    ///
    /// # Errors
    /// [`RecipeProblem::NameEmpty`], or what the language tag or the text refuse.
    pub fn in_language(language: &str, text: &str) -> Result<Self, RecipeProblem> {
        let mut line = Line::default();
        line.set(Some(Language::parse(language)?), Text::parse(text)?);
        Self::new(line)
    }

    /// The text object.
    #[must_use]
    pub fn line(&self) -> &Line {
        &self.0
    }

    /// The name for a reader whose languages are `chain` (the nearest one the name has, else any); `None` only for a name
    /// without any language, which cannot be made.
    #[must_use]
    pub fn shown(&self, chain: &LanguageChain) -> Option<String> {
        self.0.show(chain).value().map(|text| text.canonical())
    }
}
