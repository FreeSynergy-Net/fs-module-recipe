//! The sample recipes that ship as data.
//!
//! Pattern: Specification (tests).

use fs_kernel_types::{BasicValue as _, Language, LanguageChain};
use fs_recipe_module::{SAMPLE_SOURCE, Samples, Units};

#[test]
fn the_ten_samples_are_complete_and_their_instructions_exist() {
    let samples = Samples::standard(&Units::standard());
    assert_eq!(samples.recipes.len(), 10);
    assert_eq!(samples.instructions.len(), 10);
    let english = LanguageChain::new(vec![Language::parse("en").unwrap()]);
    let german = LanguageChain::new(vec![Language::parse("de").unwrap()]);
    for recipe in &samples.recipes {
        assert_ne!(recipe.lines().len(), 0);
        assert!(
            samples
                .instructions
                .iter()
                .any(|s| &s.instructions == recipe.instructions()),
            "{}",
            recipe.id()
        );
        assert!(recipe.name().shown(&english).is_some());
        assert!(recipe.name().shown(&german).is_some());
    }
    let pancakes = samples.recipes[0].name();
    assert_eq!(pancakes.shown(&german).as_deref(), Some("Pfannkuchen"));
    assert_eq!(pancakes.shown(&english).as_deref(), Some("Pancakes"));
}

#[test]
fn the_set_has_its_fixed_source_id_and_every_recipe_a_description_and_a_yield_in_servings() {
    let samples = Samples::standard(&Units::standard());
    assert_eq!(samples.source, SAMPLE_SOURCE);
    assert_eq!(SAMPLE_SOURCE, "recipe.sample");
    let german = LanguageChain::new(vec![Language::parse("de").unwrap()]);
    for recipe in &samples.recipes {
        assert_eq!(
            recipe.recipe_yield().measure().unit.canonical(),
            "ucum:{serving}"
        );
        assert_eq!(
            recipe.recipe_yield().measure().value.to_string(),
            recipe.servings().count().to_string()
        );
        assert!(recipe.description().show(&german).value().is_some());
    }
}
