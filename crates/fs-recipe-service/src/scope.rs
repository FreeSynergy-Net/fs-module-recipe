//! The scope of the form `single-record`: which recipe, for how many servings.
//!
//! Pattern: Value Object (parse once at the edge) - `recipe-pancakes` is the recipe as written, `recipe-pancakes@6` the same recipe
//! scaled to 6 servings (the answer of `recipe.scale` names it). Nothing else reads the text of a scope.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::module::kinds;
use fs_recipe_module::{RecipeId, Servings};

use crate::forms::refuse;

/// The recipe a scope names and the servings it wants, if it names some.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RecipeScope {
    pub(crate) id: RecipeId,
    pub(crate) servings: Option<Servings>,
}

impl RecipeScope {
    /// The scope as the form source got it (a `urn:uuid:` in front does not count).
    pub(crate) fn parse(text: &str) -> Result<Self, Refusal> {
        let bare = text.strip_prefix("urn:uuid:").unwrap_or(text);
        match bare.split_once('@') {
            None => Ok(Self {
                id: RecipeId::read(bare),
                servings: None,
            }),
            Some((id, servings)) => Ok(Self {
                id: RecipeId::read(id),
                servings: Some(
                    Servings::parse(servings)
                        .map_err(|e| refuse(kinds::BAD_ARGUMENTS, format!("scope: {e}")))?,
                ),
            }),
        }
    }

    /// The scope the answer of `recipe.scale` names.
    pub(crate) fn text(id: &RecipeId, servings: Servings) -> String {
        format!("{id}@{}", servings.count())
    }
}
