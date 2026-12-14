//! The keys of the commands of the kind `Recipe`.
//!
//! Pattern: Value Object - the keys are made once from the kind key `recipe`, so no caller spells a key by hand.

use fs_kernel_types::{CheckedName as _, CommandKey, KindKey, TypeProblem};

/// The commands of the first slice: list, read and scale (create and edit are cards).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeCommands {
    /// `recipe.list`: the recipes of a scope, paged.
    pub list: CommandKey,
    /// `recipe.get`: one recipe.
    pub get: CommandKey,
    /// `recipe.scale`: one recipe for other servings.
    pub scale: CommandKey,
}

impl RecipeCommands {
    /// The keys of the kind `recipe`.
    ///
    /// # Errors
    /// What the key types refuse; never for these words.
    pub fn new() -> Result<Self, TypeProblem> {
        let kind = KindKey::parse("recipe")?;
        Ok(Self {
            list: CommandKey::of(&kind, "list")?,
            get: CommandKey::of(&kind, "get")?,
            scale: CommandKey::of(&kind, "scale")?,
        })
    }

    /// All three, in the order list, get, scale.
    #[must_use]
    pub fn all(&self) -> [&CommandKey; 3] {
        [&self.list, &self.get, &self.scale]
    }
}
