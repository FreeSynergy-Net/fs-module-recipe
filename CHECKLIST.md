# Checklist: fs-module-recipe

Idea: module-recipe = a kind of ValueFlows Recipe, with scaling via Quantity (extends an existing base kind, no free-standing construction).

These are the open items for this repo.

- [ ] TP-3: kind Recipe + IngredientLine as a kind of ValueFlows Recipe (check the base and name clashes first); scaling through Quantity - waits for TP-2 (resource module) and UN-1 (units). First slice R1 done 2026-12-14 (kind `Recipe` extends `CreativeWork`, ingredient lines as exact `Quantity`, scaling with one rounding rule as data, port `Recipes` with memory store and conformance kit, 10 sample recipes, service with forms rows + single-record); open: the ValueFlows Recipe side (RecipeProcess/RecipeFlow) and the product references, below.
- [x] licence files like the sibling repos (2026-12-14)

## Open after slice R1

- [ ] Interfaces key `recipe` and its catalog entry (review N3; not this repo's change, a row in fs-kernel-interfaces / the catalog).
- [ ] Program side (fs-recipes): drop its own `sample/recipes.toml` and point to the fixed source id `recipe.sample` (the module's `data/samples.toml`, CC0); bind the forms 1:1 on the schema.org names `name`, `description`, `recipeYield`, `recipeIngredient`, `recipeInstructions`.
- [ ] MSRV: the own job `msrv.yml` (1.89, called the retired fs-release workflow and never ran) is removed 15.12.2026; the floor is now the shared data `data/msrv.toml` of fs-tool-release (1.95, same as `rust-version` here), checked by the msrv step of the tool gates. Prove it once green on the tool gate at the next tag (the UCUM crate octofhir-ucum declares no rust-version).
- [ ] `recipeIngredient` is served per line as text (`250 g Flour`); the kind declares `recipeYield` and `recipeInstructions` only, the ingredient lines are parts of the recipe (an `IngredientLine` kind with name, product and quantity is the next step with TP-2).
- [ ] `recipe.create` and `recipe.edit` (with the expected revision, as in fs-module-document): the first slice lists, opens and scales only.
- [ ] Store over fs-objects (crate `fs-recipe-store`, a second implementation of the port `Recipes`, run by the conformance kit); the service runs on the memory store seeded with the samples until then.
- [ ] Ingredient lines refer to a `Product` / `ProductGroup` of the resource module (the field exists, the samples use plain names); waits for TP-2 (resource module).
- [ ] The kind `Recipe` also extends the ValueFlows Recipe kind (two parents, diamond rule); `ingredient lines` as RecipeFlow inputs.
- [ ] Seed the steps of the sample recipes as documents of the document module (`Samples::instructions` holds their text and the references the recipes hold); the recipe page then shows the steps text.
- [ ] Unit symbols as text objects (UN D7): the recipe page shows the UCUM code (`[tbs_us]`) until then; reader's language chain from the connection instead of the fixed `en`.
- [ ] The scaled yield is a `Measure` in `{serving}` (a `Quantity` needs its dimension, which only `Dimension::admit` holds); make `Recipe::scaled` hand a `Quantity` when the port carries the `Units`.
- [ ] Quantity of a line in the unit the reader prefers (preferred units from the settings profile), converted exactly with `Quantity::convert`.
- [ ] Times (`duration`) and nutrition (USDA FoodData Central as a connection, cut standards survey); allergens stay out of the first version (EU list as data, cut D8).
- [ ] Import and export: schema.org Recipe (`fs-format-schemaorg`) and Cooklang (`fs-format-cooklang` over the `cooklang` crate).
- [ ] Settings profile for the scaling rule and the page size (both ship as data defaults now): the rule replaced by a profile, nothing picks its own.
- [x] Remove the DEV-ONLY `[patch]` block of Cargo.toml and take registry versions once fs-kernel-types 0.1.12 (the base kinds) and the 0.7.0 line are tagged. (2026-12-15, branch unreviewed/tag-prep: no patch remains)
- [ ] Release caller (`.github/workflows/release.yml`, Windows build and smoke test), `metainfo.xml`, `catalog/settings.toml`: the module package (rides v0.0.1; written 2026-12-16 on branch `unreviewed/release-caller`, tick when landed and the first release run is green)
- [ ] First CI run on the branch head (fmt, clippy, tests, the windows job).
- [ ] FULL review and mutation tests of fs-recipe-module and fs-recipe-service before V1.

Prepared with the help of an AI assistant (Claude).
- [x] Drop the person DEV patch (fs-module-person 48b3f64e) in the workspace `Cargo.toml` at the person 0.7.0 tag (fs-person-service 0.7.0 served; tag from C2). (2026-12-15)
- [ ] 21.12. Allergens and dietary flags not in first proof · allergen, vegan, gluten-free and can-replace flags wait for the legal rules; the fourteen EU allergens are data with their legal reference
- [ ] 21.12. First CI run on the branch head (format, clippy, tests, Windows job)
- [ ] 21.12. Import and export of Cooklang (crate fs-format-cooklang over the cooklang crate)
- [ ] 21.12. Import and export of schema.org Recipe (crate fs-format-schemaorg)
- [ ] 21.12. Ingredient lines refer to a Product or ProductGroup of the resource module · The field exists; the samples use plain names; waits for TP-2.
- [ ] 21.12. IngredientLine kind (name, product, quantity) as the next step · recipeIngredient is served per line as text today; the kind declares recipeYield and recipeInstructions only.
- [ ] 21.12. MSRV check: the shared floor data/msrv.toml of fs-tool-release (1.95) replaces the own job msrv.yml, which is removed; prove it green on the tool gate at the next tag · The UCUM crate declares no rust-version. (started)
- [ ] 21.12. Recipe kind also extends the ValueFlows Recipe kind (two parents, diamond rule); ingredient lines as RecipeFlow inputs
- [ ] 21.12. Recipe module item TP-3 · Item TP-3 waits for the module MV-2 work
- [ ] 21.12. Recipe needs check with alternatives · A person states needs (vegan, gluten free); the program says at once what does not fit and suggests alternatives by walking the tree
- [ ] 21.12. Recipe quantity yield and create and edit · quantity yield, store over the object log, create and edit are open
- [ ] 21.12. Recipe slice on creative work and table · Recipes are the first real proof of document and table: ingredients as table rows with measures, steps as document content; module, ten sample recipes and scaling servings as first slice
- [ ] 21.12. Recipe waits for the CreativeWork base · The base is built in the movies cut, so the recipe package must wait or the base must move
- [ ] 21.12. Scaled yield as a Measure in serving units · A Quantity needs its dimension, which only Dimension::admit holds; Recipe::scaled should hand a Quantity when the port carries the units.
- [ ] 21.12. Seed the steps of the sample recipes as documents of the document module · The recipe page then shows the steps text.
- [ ] 21.12. Settings profile for the scaling rule and page size · The rule is replaced by a profile so that nothing picks its own.
- [ ] 21.12. Show a line's quantity in the unit the reader prefers · Preferred units come from the settings profile; conversion is exact with Quantity::convert.
- [ ] 21.12. Times (duration) and nutrition from USDA FoodData Central as a connection · Waits for the standards survey cut.
- [ ] 21.12. TP-3 rest: the ValueFlows Recipe side (RecipeProcess and RecipeFlow) and product references · Waits for TP-2 (resource module) and UN-1 (units).
- [ ] 21.12. Unit symbols as text objects (UCUM code such as [tbs_us] is shown until then) and the reader's language chain from the connection
- [ ] 25.12. Package layout of the sample set (the host repo fs-kernel-object-host, `sample_set`): the host's sample start reads `<module folder>/samples.toml` NEXT TO `catalog/` (bounded trusted-path read, in-memory store of that process only; the real start never seeds). Here the samples are `crates/fs-recipe-module/data/samples.toml`: with the sheet conversion (CUT-recipe-sheet) move/copy the 10 sample recipes to `samples.toml` at the module root and have the package install it at the module folder root (spec side: fs-lib-package-spec); the sheet-only package 0.0.2 carries no samples file, so the window is empty today; text values may be `{ en, de }` per field (host test TS-12)
