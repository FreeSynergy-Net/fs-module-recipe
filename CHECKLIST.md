# Checklist: fs-module-recipe

- [ ] 29.12. The program fs-recipes shows the ten samples under the fixed source name `recipe.sample` (its fill `forms/recipes.fill.toml`, `[[sample.set]] fixed`): the module serves `samples.toml` under that name for `--sample-data` (owner of the sample import: check how a fixed set is named now) or the program's fill is changed to the name the host knows; a row proves that the ten recipes with their ingredient lines load from it.
- [ ] Scaling native `recipe-tools.scale` (exact amounts for other servings; a cut amount is marked, never shown as exact; whole-number units round half-up; the rounding rule is a settings profile with the old `scaling.toml` values as its default). Waits for the unit and quantity objects on main and for the typed read answer and native data files of the host; the old rule tests are in the history of this repo (`crates/fs-recipe-module/tests/rules.rs`, state 15a3d86). It declares the same `ai_access` as its kind and reads the recipe as the caller.
- [ ] Rule "recipeYield is above zero and in the unit C62" (record rule with a text that says why, or a check inside the native); the sheet has no word for it yet.
- [ ] The sheet reader knows no basic word `quantity` (words come from fs-types): the yield and the amount are OWNED references to the object kind `Quantity`; when the tool gets the word (or the object kind is known to it), switch the two fields.
- [ ] Check the wire form of a quantity in `samples.toml` (`"250 GRM"`) against the host import of the quantity object.
- [ ] The base kind `CreativeWork` and the target kinds `Writing` (steps) are named in the sheet as the document module and the base kinds define them; check at the first sheet run.
- [ ] Step texts of the ten samples as documents of the document module (the old texts are in the history of this repo, `data/samples.toml` at 15a3d86); then `recipeInstructions` is set in `samples.toml`.
- [ ] Product reference of an ingredient line (kind of the resource module): add the field when that kind exists.
- [ ] `purge` stays out of the sets until the host enforces `human_only` on a shared word of a joined set.
- [ ] Import and export: schema.org Recipe (`fs-format-schemaorg`) and Cooklang (`fs-format-cooklang`) are format packages, not code here.
- [ ] Allergens, vegan and gluten-free flags wait for the legal rules; the fourteen EU allergens are data with their legal reference.
- [ ] Times (duration) and nutrition as a connection; the recipe also extends the ValueFlows Recipe kind (two parents).
- [ ] Program `fs-recipes`: its form names the host words and forms and the scaling word; it lands after this module.
- [ ] Repo and package name: the repo is `fs-module-recipe`, the package `fs-module-recipes`; a better repo name is a breaking head of its own.
- [ ] Release caller: the first release run is green on a tag.
- [ ] Rule tests (kit rows) over the sheet served by the host: the rules of the old tests as rows.

Prepared with the help of an AI assistant (Claude).
