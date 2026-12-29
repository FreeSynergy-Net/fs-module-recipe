# Changelog

Version = tag.

## 0.1.0 - not released

The module is now DATA: the sheet `commands.toml` (module `recipes`, kinds `recipe` and `ingredient-line`) and `samples.toml` (ten sample recipes with Recommendation 20 unit codes); no Rust. The new package `fs-module-recipes` replaces (Obsoletes) the old package `fs-module-recipe` 0.0.1. The crates `fs-recipe-module` and `fs-recipe-service` are deleted with their store, forms and scaling code: the exact scaling comes back as a native over the unit objects (CHECKLIST). Written with the help of Claude Sonnet 5.5 (Anthropic).

## 0.0.1 - 15.12.2026

Working version, only lightly tested, may change.

- This tag publishes the library crates and the module package fs-module-recipe (RPM, Windows x86_64).
- Module package pieces: the release caller (`release.yml`, kind module, name `recipe`, service `fs-recipe-service`, Windows x86_64 on), `metainfo.xml` and `catalog/settings.toml`. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Pin-only wave to fs-kernel-rpc 0.7.0: fs-rpc, fs-kernel-rights, fs-kernel-service-shell 0.7.0, fs-kernel-types 0.1.13, rust-version 1.95; the rpc, interfaces and types dev patches are dropped (served); fs-person-service 0.7.0 comes from the registry, no patch and no git source remain. No code change was needed. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice R1: the crate `fs-recipe-module` (kind `Recipe` extends `CreativeWork`; `RecipeName` as a text object, `Servings`, `IngredientLine` with an exact `Quantity`, `StepsRef` by reference; exact scaling with one rounding rule as data; port `Recipes` with `MemoryRecipes`; ten sample recipes and the dimensions as TOML data; conformance kit behind the feature `conformance`) and the crate `fs-recipe-service` (rows and single-record forms, `recipe.list`, `recipe.get`, `recipe.scale`, catalog, texts en and de). Development patch to fs-kernel-types main 8f25e487. Written with the help of Claude Sonnet 5.5 (Anthropic).
- R1b (review b9 M1, M2, N): one vocabulary = schema.org Recipe (`name`, `description` en+de, `recipeYield` as a quantity of `{serving}`, `recipeIngredient`, `recipeInstructions` by reference); the shipped samples are the one set with the fixed source id `recipe.sample`; repin interfaces f69d008c and rpc 59e40442; MSRV job.
