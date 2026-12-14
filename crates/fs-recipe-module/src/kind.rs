//! The kind `Recipe` as a description of fs-kernel-types.
//!
//! Pattern: Builder (a `KindSheet` resolved against the published base kinds) - `Recipe` extends `CreativeWork` (so it has its name,
//! description, language and licence) and adds only what a recipe is: its yield (`recipeYield`, a quantity of `{serving}`) and the reference to its instructions (`recipeInstructions`). The ingredient lines
//! are parts of the recipe, not fields of the kind (they are quantities with a dimension, kept by the recipe).

use fs_kernel_types::{
    BaseKinds, BasicType, CheckedName as _, DescriptionProblem, DimensionName, FieldDescription,
    KindName, KindSheet, TypeDescription, TypeRegistry,
};

/// The standard the kind is mapped to (schema.org `Recipe`; the `ValueFlows` Recipe is the economic side, a card).
pub const RECIPE_STANDARD: &str = "https://schema.org/Recipe";

/// The kind `Recipe`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RecipeKind;

impl RecipeKind {
    /// The name of the kind.
    ///
    /// # Panics
    /// Never: `Recipe` is a valid kind name.
    #[must_use]
    pub fn name() -> KindName {
        KindName::parse("Recipe").expect("`Recipe` is a valid kind name")
    }

    /// The kind it extends.
    #[must_use]
    pub fn parent() -> KindName {
        KindName::creative_work()
    }

    /// The sheet: the own fields only, with the parent named.
    ///
    /// # Errors
    /// What the description refuses (never for this sheet).
    ///
    /// # Panics
    /// Never: `number` is a valid dimension name.
    pub fn sheet() -> Result<KindSheet, DescriptionProblem> {
        let own = TypeDescription::new("Recipe", "recipe", RECIPE_STANDARD, "recipe")
            .field(
                FieldDescription::new("recipeYield", BasicType::Measure)
                    .required()
                    .dimension(DimensionName::parse("number").expect("a dimension name"))
                    .label("recipe.recipe-yield"),
            )
            .field(
                FieldDescription::new("recipeInstructions", BasicType::Reference)
                    .label("recipe.recipe-instructions"),
            );
        Ok(KindSheet::new(own)?.extends(Self::parent()))
    }

    /// The kind resolved against the base kinds (fields of `Object` and `CreativeWork` first, then its own).
    ///
    /// # Errors
    /// What the resolving refuses (never for this sheet).
    pub fn registry() -> Result<TypeRegistry, DescriptionProblem> {
        let mut registry = TypeRegistry::new();
        registry.resolve(vec![Self::sheet()?], &BaseKinds)?;
        Ok(registry)
    }
}
