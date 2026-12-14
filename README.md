# fs-module-recipe

The recipe module: a recipe is a kind of the ValueFlows Recipe, with ingredient lines that refer to products and with scaling through exact quantities. Other programs reuse it; this module holds the recipe data and its rules.

## Status

First slice R1: the kind `Recipe` (a `CreativeWork`), ingredient lines as exact quantities (UCUM units from the table of fs-kernel-types), exact scaling to other servings with one rounding rule that is data, the port `Recipes` with a memory store and its conformance kit, ten sample recipes as TOML data (source id `recipe.sample`), and the service `fs-recipe-service` (forms `rows@1.0.0` and `single-record@1.2.0` over the schema.org names `name`, `description`, `recipeYield` (a quantity of `{serving}`), `recipeIngredient`, `recipeInstructions` (by reference to a document); commands `recipe.list`, `recipe.get`, `recipe.scale`). Working version, only lightly tested, may change. Open items: CHECKLIST.md. Allergens, vegan and gluten-free are not part of the first version.

| crate | what |
|---|---|
| `fs-recipe-module` | kind, values, scaling, port, memory store, samples (`data/`), conformance kit |
| `fs-recipe-service` | `ModuleCore` adapter, forms, catalog, texts, composition root |

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
