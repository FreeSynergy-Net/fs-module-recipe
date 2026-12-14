//! The rows every store of the port `Recipes` must pass. A crate that implements the port runs them on its own store.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row on a store seeded with the sample recipes; the rows say
//! what the port promises and nothing about where the recipes live. Behind the feature `conformance`.

use std::future::Future;

use fs_kernel_types::Decimal;

use crate::{PageRequest, Recipe, RecipeId, RecipeProblem, Recipes, Samples, Servings, Units};

/// The sample recipes a store of the kit is seeded with.
#[must_use]
pub fn seed() -> Vec<Recipe> {
    Samples::standard(&Units::standard()).recipes
}

/// Runs every row; `make` gives a fresh store holding exactly the recipes it is given.
///
/// # Panics
/// A row that the store does not meet.
pub async fn run<R, F, Fut>(make: F)
where
    R: Recipes,
    F: Fn(Vec<Recipe>) -> Fut,
    Fut: Future<Output = R>,
{
    seeded_recipe_reads_back(&make(seed()).await).await;
    unknown_id_is_not_found(&make(seed()).await).await;
    list_is_paged_in_order(&make(seed()).await).await;
    same_servings_changes_nothing(&make(seed()).await).await;
    more_servings_scale_every_line(&make(seed()).await).await;
}

async fn seeded_recipe_reads_back(store: &impl Recipes) {
    let first = seed().remove(0);
    assert_eq!(store.get(first.id()).await.unwrap(), first);
}

async fn unknown_id_is_not_found(store: &impl Recipes) {
    let id = RecipeId::read("recipe-nobody-cooks");
    assert_eq!(
        store.get(&id).await.err(),
        Some(RecipeProblem::NotFound(id.clone()))
    );
    assert_eq!(
        store.scale(&id, Servings::new(2).unwrap()).await.err(),
        Some(RecipeProblem::NotFound(id))
    );
}

async fn list_is_paged_in_order(store: &impl Recipes) {
    let all = seed();
    let page = store.list(PageRequest { skip: 1, take: 2 }).await.unwrap();
    assert_eq!(page.total, all.len());
    assert_eq!(page.items, all[1..3]);
    let beyond = store
        .list(PageRequest { skip: 500, take: 2 })
        .await
        .unwrap();
    assert_eq!(beyond.items.len(), 0);
    assert_eq!(beyond.total, all.len());
}

async fn same_servings_changes_nothing(store: &impl Recipes) {
    let first = seed().remove(0);
    let scaled = store.scale(first.id(), first.servings()).await.unwrap();
    for (was, now) in first.lines().iter().zip(scaled.lines()) {
        assert_eq!(&was.amount().measure().value, &now.amount().value);
        assert!(!now.rounded());
    }
}

async fn more_servings_scale_every_line(store: &impl Recipes) {
    // The first sample is written for 4: for 8 every amount is twice as much.
    let first = seed().remove(0);
    assert_eq!(first.servings().count(), 4);
    let scaled = store
        .scale(first.id(), Servings::new(8).unwrap())
        .await
        .unwrap();
    let twice = Decimal::parse("2").unwrap();
    for (was, now) in first.lines().iter().zip(scaled.lines()) {
        let expected = was.amount().measure().value.checked_mul(&twice).unwrap();
        assert_eq!(now.amount().value, expected);
    }
}
