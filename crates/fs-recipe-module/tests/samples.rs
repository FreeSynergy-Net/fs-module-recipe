//! The sample recipes that ship as data.
//!
//! Pattern: Specification (tests).

use fs_kernel_types::{BasicValue as _, Language, LanguageChain};
use fs_recipe_module::{Samples, Units};

#[test]
fn the_ten_samples_are_complete_and_their_steps_exist() {
    let samples = Samples::standard(&Units::standard());
    assert_eq!(samples.recipes.len(), 10);
    assert_eq!(samples.steps.len(), 10);
    let english = LanguageChain::new(vec![Language::parse("en").unwrap()]);
    let german = LanguageChain::new(vec![Language::parse("de").unwrap()]);
    for recipe in &samples.recipes {
        assert_ne!(recipe.lines().len(), 0);
        assert!(
            samples.steps.iter().any(|s| &s.steps == recipe.steps()),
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
