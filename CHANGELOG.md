# Changelog

Version = tag.

## Unreleased

- Module package pieces: the release caller (`release.yml`, kind module, name `recipe`, service `fs-recipe-service`, Windows x86_64 on), `metainfo.xml` and `catalog/settings.toml`. Written with the help of Claude Sonnet 5.5 (Anthropic).

## 0.0.1 - 15.12.2026

Working version, only lightly tested, may change.

- This tag publishes the library crates only; the program package of the service comes with the release caller (card, 0.0.2).
- Pin-only wave to fs-kernel-rpc 0.7.0: fs-rpc, fs-kernel-rights, fs-kernel-service-shell 0.7.0, fs-kernel-types 0.1.13, rust-version 1.95; the rpc, interfaces and types dev patches are dropped (served); fs-person-service 0.7.0 comes from the registry, no patch and no git source remain. No code change was needed. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice R1: the crate `fs-recipe-module` (kind `Recipe` extends `CreativeWork`; `RecipeName` as a text object, `Servings`, `IngredientLine` with an exact `Quantity`, `StepsRef` by reference; exact scaling with one rounding rule as data; port `Recipes` with `MemoryRecipes`; ten sample recipes and the dimensions as TOML data; conformance kit behind the feature `conformance`) and the crate `fs-recipe-service` (rows and single-record forms, `recipe.list`, `recipe.get`, `recipe.scale`, catalog, texts en and de). Development patch to fs-kernel-types main 8f25e487. Written with the help of Claude Sonnet 5.5 (Anthropic).
- R1b (review b9 M1, M2, N): one vocabulary = schema.org Recipe (`name`, `description` en+de, `recipeYield` as a quantity of `{serving}`, `recipeIngredient`, `recipeInstructions` by reference); the shipped samples are the one set with the fixed source id `recipe.sample`; repin interfaces f69d008c and rpc 59e40442; MSRV job.
