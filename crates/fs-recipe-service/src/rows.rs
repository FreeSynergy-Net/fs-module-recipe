//! A recipe as a record of the form `rows` or `single-record`.
//!
//! Pattern: Adapter (Projection) - the recipe of the port as a `RecordView` by the field names of `catalog/forms.json`; the module
//! delivers the values as text, one `ingredient` value per line in the order of the recipe, and lists what it offers on the record.

use fs_kernel_interfaces::module::{RecordView, Value};
use fs_kernel_types::{BasicValue as _, Language, LanguageChain, Line, Measure, Prose, UnitRef};
use fs_recipe_module::{InstructionsRef, Recipe, RecipeId, RecipeName, ScaledRecipe};

use crate::forms::COMMAND_SCALE;

/// The language the texts of a record are shown in until the connection says its reader's (a card: the reader's language chain).
const SHOWN_IN: &str = "en";

fn chain() -> LanguageChain {
    LanguageChain::new(vec![Language::parse(SHOWN_IN).expect("a language tag")])
}

fn value(path: &str, text: &str) -> Value {
    Value::new(path, text)
}

fn shown(line: &Line) -> String {
    line.show(&chain())
        .value()
        .map(|t| t.canonical())
        .unwrap_or_default()
}

/// The unit as people write it: the UCUM code, an annotation (`{piece}`) as its word.
fn symbol(unit: &UnitRef) -> String {
    let code = unit.canonical();
    let code = code.strip_prefix("ucum:").unwrap_or(&code);
    code.trim_matches(|c| c == '{' || c == '}').to_owned()
}

/// An amount as people read it: the number and the unit, `~` in front when it was cut.
fn measure_text(measure: &Measure, rounded: bool) -> String {
    format!(
        "{}{} {}",
        if rounded { "~" } else { "" },
        measure.value,
        symbol(&measure.unit)
    )
}

fn ingredient(measure: &Measure, name: &Line, rounded: bool) -> Value {
    value(
        "recipeIngredient",
        &format!("{} {}", measure_text(measure, rounded), shown(name)),
    )
}

fn description(prose: &Prose) -> String {
    prose
        .show(&chain())
        .value()
        .map(|t| t.canonical())
        .unwrap_or_default()
}

fn shell(
    id: &RecipeId,
    name: &RecipeName,
    prose: &Prose,
    recipe_yield: &Measure,
    mut values: Vec<Value>,
) -> RecordView {
    let mut view = RecordView::default();
    id.as_str().clone_into(&mut view.id);
    values.insert(0, value("name", &name.shown(&chain()).unwrap_or_default()));
    values.insert(1, value("description", &description(prose)));
    values.insert(2, value("recipeYield", &measure_text(recipe_yield, false)));
    view.values = values;
    view.may = vec![COMMAND_SCALE.to_owned()];
    view
}

fn instructions(reference: &InstructionsRef) -> Value {
    value("recipeInstructions", reference.as_str())
}

/// The line of a recipe in the list: name, description and yield.
#[must_use]
pub(crate) fn row(recipe: &Recipe) -> RecordView {
    shell(
        recipe.id(),
        recipe.name(),
        recipe.description(),
        recipe.recipe_yield().measure(),
        Vec::new(),
    )
}

/// The whole recipe as written: name, description, yield, one value per ingredient line, the instructions reference.
#[must_use]
pub(crate) fn whole(recipe: &Recipe) -> RecordView {
    let mut values: Vec<Value> = recipe
        .lines()
        .iter()
        .map(|l| ingredient(l.amount().measure(), l.name(), false))
        .collect();
    values.push(instructions(recipe.instructions()));
    shell(
        recipe.id(),
        recipe.name(),
        recipe.description(),
        recipe.recipe_yield().measure(),
        values,
    )
}

/// The recipe scaled to other servings; a `~` in front of an amount says it was cut (it does not terminate or counts things).
#[must_use]
pub(crate) fn scaled(recipe: &ScaledRecipe) -> RecordView {
    let mut values: Vec<Value> = recipe
        .lines()
        .iter()
        .map(|l| ingredient(l.amount(), l.name(), l.rounded()))
        .collect();
    values.push(instructions(recipe.instructions()));
    shell(
        recipe.id(),
        recipe.name(),
        recipe.description(),
        &recipe.recipe_yield(),
        values,
    )
}
