//! The kind Recipe of this crate, the exact scaling and the rules of the values.
//!
//! Pattern: Specification (tests) - every number is checked exactly (`Decimal` equality), never as a float.

use fs_kernel_types::{Decimal, KindName};
use fs_recipe_module::{
    Recipe, RecipeCommands, RecipeId, RecipeKind, RecipeProblem, Samples, ScalingRule, Servings,
    Units,
};

fn recipes() -> Vec<Recipe> {
    Samples::standard(&Units::standard()).recipes
}

fn recipe(id: &str) -> Recipe {
    recipes()
        .into_iter()
        .find(|r| r.id() == &RecipeId::read(id))
        .unwrap()
}

fn dec(text: &str) -> Decimal {
    Decimal::parse(text).unwrap()
}

fn servings(n: u32) -> Servings {
    Servings::new(n).unwrap()
}

/// A one-recipe sample file with one line of the given amount, for 3 servings.
fn one_line(amount: &str) -> String {
    format!(
        "source = \"test\"\n\n[[recipe]]\nid = \"r\"\nname = {{ en = \"R\" }}\ndescription = {{ en = \"D\" }}\nrecipeYield = \"3 ucum:{{serving}}\"\nrecipeInstructions = \"s\"\nrecipeIngredient = [{{ name = {{ en = \"X\" }}, amount = \"{amount}\" }}]\n\n[[instructions]]\nid = \"s\"\ntext = \"Mix.\"\n"
    )
}

#[test]
fn the_kind_recipe_extends_creative_work_and_adds_yield_and_instructions() {
    let registry = RecipeKind::registry().unwrap();
    let kind = registry.get("Recipe").unwrap();
    kind.validate().unwrap();
    assert_eq!(kind.parents(), [KindName::creative_work()]);
    for field in ["name", "description", "recipeYield", "recipeInstructions"] {
        assert!(kind.find_field(field).is_some(), "{field}");
    }
    assert!(kind.find_field("recipeYield").unwrap().required);
}

#[test]
fn the_three_command_keys_are_made_from_the_kind_key() {
    let said: Vec<String> = RecipeCommands::new()
        .unwrap()
        .all()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(said, ["recipe.list", "recipe.get", "recipe.scale"]);
}

#[test]
fn servings_are_a_whole_number_above_zero() {
    assert_eq!(
        Servings::new(0).err(),
        Some(RecipeProblem::ServingsNotPositive)
    );
    for bad in ["0", "-2", "two", "", "1.5"] {
        assert_eq!(
            Servings::parse(bad).err(),
            Some(RecipeProblem::ServingsNotPositive),
            "{bad}"
        );
    }
    assert_eq!(Servings::parse(" 6 ").unwrap().count(), 6);
}

#[test]
fn four_to_six_servings_scales_every_line_exactly() {
    let scaled = recipe("recipe-pancakes")
        .scaled(servings(6), &ScalingRule::standard())
        .unwrap();
    let amounts: Vec<String> = scaled
        .lines()
        .iter()
        .map(|l| l.amount().to_parts().0)
        .collect();
    assert_eq!(amounts, ["375", "750", "3", "1.5", "0.375"]);
    assert!(scaled.lines().iter().all(|l| !l.rounded()));
    assert_eq!(scaled.from().count(), 4);
    assert_eq!(scaled.servings().count(), 6);
}

#[test]
fn units_stay_as_entered() {
    let scaled = recipe("recipe-lentil-soup")
        .scaled(servings(12), &ScalingRule::standard())
        .unwrap();
    let lines = scaled.lines();
    assert_eq!(
        lines[2].amount().to_parts(),
        ("3".to_owned(), "ucum:L".to_owned())
    );
    assert_eq!(
        lines[0].amount().to_parts(),
        ("600".to_owned(), "ucum:g".to_owned())
    );
}

#[test]
fn a_third_of_a_cup_is_cut_once_by_the_rule_and_says_so() {
    // 1 cup for 6 servings is 1/3 cup for 2: it never terminates, so it is cut (half-even, 2 places) and marked.
    let scaled = recipe("recipe-rice-pudding")
        .scaled(servings(2), &ScalingRule::standard())
        .unwrap();
    let rice = &scaled.lines()[0];
    assert_eq!(rice.amount().value, dec("0.33"));
    assert!(rice.rounded());
    // The sugar is exact (3 tablespoons for 6 is 1 for 2).
    assert_eq!(scaled.lines()[2].amount().value, dec("1"));
    assert!(!scaled.lines()[2].rounded());
}

#[test]
fn the_places_of_the_rule_are_data() {
    let three = ScalingRule::from_toml(
        "places = 3\nrounding = \"half-even\"\nwhole_dimensions = [\"number\"]\nwhole_rounding = \"half-up\"\n",
    )
    .unwrap();
    let scaled = recipe("recipe-rice-pudding")
        .scaled(servings(2), &three)
        .unwrap();
    assert_eq!(scaled.lines()[0].amount().value, dec("0.333"));
}

#[test]
fn counts_of_things_round_to_whole_numbers_by_the_rule() {
    // 1 egg for 12 cookies: for 18 it is 1.5 -> 2 (half-up), for 6 it is 0.5 -> 1; for 24 it is exact.
    let cookies = recipe("recipe-oat-cookies");
    let egg = |n| {
        cookies
            .scaled(servings(n), &ScalingRule::standard())
            .unwrap()
            .lines()[4]
            .clone()
    };
    assert_eq!(egg(18).amount().value, dec("2"));
    assert!(egg(18).rounded());
    assert_eq!(egg(6).amount().value, dec("1"));
    assert_eq!(egg(24).amount().value, dec("2"));
    assert!(!egg(24).rounded());
}

#[test]
fn zero_and_negative_servings_or_amounts_are_refused() {
    let units = Units::standard();
    for amount in ["0 ucum:g", "-5 ucum:g"] {
        assert_eq!(
            Samples::from_toml(&one_line(amount), &units).err(),
            Some(RecipeProblem::AmountNotPositive),
            "{amount}"
        );
    }
    assert!(matches!(
        Samples::from_toml(&one_line("1 ucum:km"), &units).err(),
        Some(RecipeProblem::UnitNotListed(_))
    ));
    let zero_servings = one_line("1 ucum:g").replace("3 ucum:{serving}", "0 ucum:{serving}");
    assert_eq!(
        Samples::from_toml(&zero_servings, &units).err(),
        Some(RecipeProblem::ServingsNotPositive)
    );
}

#[test]
fn an_unknown_rounding_word_or_too_many_places_is_refused() {
    assert!(
        ScalingRule::from_toml(
            "places = 2\nrounding = \"banker\"\nwhole_dimensions = []\nwhole_rounding = \"up\"\n"
        )
        .is_err()
    );
    assert!(
        ScalingRule::from_toml(
            "places = 40\nrounding = \"up\"\nwhole_dimensions = []\nwhole_rounding = \"up\"\n"
        )
        .is_err()
    );
}
