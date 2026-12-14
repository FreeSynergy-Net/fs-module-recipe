# Changelog

Version = tag.

## Unreleased

- Slice R1: the crate `fs-recipe-module` (kind `Recipe` extends `CreativeWork`; `RecipeName` as a text object, `Servings`, `IngredientLine` with an exact `Quantity`, `StepsRef` by reference; exact scaling with one rounding rule as data; port `Recipes` with `MemoryRecipes`; ten sample recipes and the dimensions as TOML data; conformance kit behind the feature `conformance`) and the crate `fs-recipe-service` (rows and single-record forms, `recipe.list`, `recipe.get`, `recipe.scale`, catalog, texts en and de). Development patch to fs-kernel-types main 8f25e487. Written with the help of Claude Sonnet 5.5 (Anthropic).
