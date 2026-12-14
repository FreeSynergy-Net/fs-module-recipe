//! The recipe service end to end: list, open, scale for other servings, refusals, a bot at the door.
//!
//! Pattern: Scenario test - a real `Guarded<RecipeCore>` over the memory store with the sample recipes, called over the socket like a
//! frontend.
#![cfg(unix)]

mod common;

use common::{all, field, invoke, me, page_with, serve, stranger};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::{AllBots, OsUserIsPerson};
use tokio::task::LocalSet;

const ROWS: &str = "rows@1.0.0";
const RECORD: &str = "single-record@1.2.0";
const PANCAKES: &str = "recipe-pancakes";

macro_rules! connected {
    ($s:ident, $body:block) => {{
        let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
        LocalSet::new()
            .run_until(async {
                let (socket, _stop) = serve(dir.path(), me(), OsUserIsPerson).await;
                let c = fs_rpc::connect::<form_source::Client>(&socket)
                    .await
                    .unwrap();
                let $s = &c.client;
                $body
            })
            .await;
    }};
}

#[tokio::test(flavor = "current_thread")]
async fn the_ten_sample_recipes_are_listed_and_one_opens_as_written() {
    connected!(s, {
        let list = page_with(s, ROWS, "all", "", 0).await.unwrap();
        assert_eq!(list.total, Some(10));
        assert_eq!(list.may.len(), 0);
        let row = &list.rows[0];
        assert_eq!(row.0, PANCAKES);
        assert_eq!(field(row, "name"), "Pancakes");
        assert_eq!(
            field(row, "description"),
            "Thin, soft pancakes from a simple batter."
        );
        assert_eq!(field(row, "recipeYield"), "4 serving");
        assert_eq!(row.1, ["recipe.scale"]);

        let open = page_with(s, RECORD, PANCAKES, "", 0).await.unwrap();
        let recipe = &open.rows[0];
        assert_eq!(field(recipe, "recipeYield"), "4 serving");
        assert_eq!(all(recipe, "recipeIngredient")[0], "250 g Flour");
        assert_eq!(all(recipe, "recipeIngredient").len(), 5);
        assert_eq!(field(recipe, "recipeInstructions"), "instructions-pancakes");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn scaling_four_to_six_servings_answers_the_view_and_shows_exact_amounts() {
    connected!(s, {
        let said = invoke(s, "recipe.scale", PANCAKES, &[("servings", "6")]).await;
        assert!(!said.failed, "{said:?}");
        assert_eq!(
            (said.text.as_str(), said.record.as_str()),
            ("recipe-scaled", "recipe-pancakes@6")
        );

        let view = page_with(s, RECORD, &said.record, "", 0).await.unwrap();
        let recipe = &view.rows[0];
        assert_eq!(field(recipe, "recipeYield"), "6 serving");
        assert_eq!(
            all(recipe, "recipeIngredient"),
            [
                "375 g Flour",
                "750 mL Milk",
                "3 piece Egg",
                "1.5 [tbs_us] Sugar",
                "0.375 [tsp_us] Salt"
            ]
        );
        // The recipe as written did not change.
        let written = page_with(s, RECORD, PANCAKES, "", 0).await.unwrap();
        assert_eq!(field(&written.rows[0], "recipeYield"), "4 serving");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn an_amount_that_never_ends_is_cut_and_marked() {
    connected!(s, {
        let view = page_with(s, RECORD, "recipe-rice-pudding@2", "", 0)
            .await
            .unwrap();
        assert_eq!(
            all(&view.rows[0], "recipeIngredient")[0],
            "~0.33 [cup_us] Pudding rice"
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn zero_negative_and_unknown_are_refused() {
    connected!(s, {
        for bad in ["0", "-3", "many", ""] {
            let said = invoke(s, "recipe.scale", PANCAKES, &[("servings", bad)]).await;
            assert!(said.failed, "{bad}: {said:?}");
        }
        let none = invoke(s, "recipe.scale", "recipe-nobody", &[("servings", "2")]).await;
        assert!(none.failed);
        assert_eq!(none.kind, "form-source-unknown-record");
        assert!(
            page_with(s, RECORD, "recipe-pancakes@0", "", 0)
                .await
                .is_err()
        );
        assert!(page_with(s, RECORD, "recipe-nobody", "", 0).await.is_err());
        let unknown = invoke(s, "recipe.create", "", &[("name", "X")]).await;
        assert!(unknown.failed);
    });
}

#[tokio::test(flavor = "current_thread")]
async fn the_list_is_paged_by_the_cursor() {
    connected!(s, {
        let first = page_with(s, ROWS, "all", "", 4).await.unwrap();
        assert_eq!(first.rows.len(), 4);
        assert_eq!(first.next, "4");
        let last = page_with(s, ROWS, "all", "8", 4).await.unwrap();
        assert_eq!(last.rows.len(), 2);
        assert_eq!(last.next, "");
        let count = invoke(s, "recipe.list", "", &[("limit", "4")]).await;
        assert_eq!(
            (count.text.as_str(), count.record.as_str()),
            ("recipe-list:4:more", "4")
        );
        let got = invoke(s, "recipe.get", "", &[("id", PANCAKES)]).await;
        assert_eq!(
            (got.text.as_str(), got.record.as_str()),
            ("recipe-found", PANCAKES)
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bot_is_refused_at_the_door_and_another_person_is_refused_by_the_rules() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), me(), AllBots).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let said = invoke(&c.client, "recipe.scale", PANCAKES, &[("servings", "6")]).await;
            assert!(
                said.failed && said.kind == "form-source-forbidden",
                "{said:?}"
            );
            assert!(page_with(&c.client, ROWS, "all", "", 0).await.is_err());
        })
        .await;
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), stranger(), OsUserIsPerson).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let said = invoke(&c.client, "recipe.scale", PANCAKES, &[("servings", "6")]).await;
            assert!(said.failed, "{said:?}");
        })
        .await;
}
