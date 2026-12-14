//! The recipe module as a `ModuleCore` for `fs_rpc::Guarded`: the forms `rows` and `single-record`, and the commands `recipe.list`,
//! `recipe.get` and `recipe.scale`, and nothing else.
//!
//! Pattern: Adapter - binds `FormSource` (`page`, `invoke`) to the port `Recipes` (generic, so every store runs the very same core).
//! The order check -> change -> report stands once in `Guarded<RecipeCore>`. Deviation: no command changes anything yet (create, edit
//! and delete are cards), so `changes` is empty and `command_of` names nothing; the door answers `unknown-change` to every revert.
//! Rights are asked by `Guarded` and, once more before any read of the store, by `page`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
#![allow(clippy::unused_async_trait_impl)] // the trait is async, some methods have nothing to await

use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    ModuleCore, ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef,
};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_types::Utc;
use fs_recipe_module::{PageRequest, Recipes};

use crate::catalog::declared;
use crate::errors::refusal_of;
use crate::forms::{
    COMMAND_GET, COMMAND_LIST, COMMAND_SCALE, LEVEL, PROVIDER, Served, refuse, served,
};
use crate::limits::Limits;
use crate::rows::{row, scaled, whole};
use crate::scope::RecipeScope;

/// The recipe module over one store of recipes, the limits it keeps and the rules that say who may.
pub struct RecipeCore<R> {
    pub(crate) recipes: R,
    pub(crate) limits: Limits,
    rules: Box<dyn RightsRules>,
    declared: Declaration,
}

impl<R: Recipes + 'static> RecipeCore<R> {
    /// The module over `recipes` with these `limits`; `rules` say who may.
    #[must_use]
    pub fn new(recipes: R, limits: Limits, rules: Box<dyn RightsRules>) -> Self {
        Self {
            recipes,
            limits,
            rules,
            declared: declared(),
        }
    }

    async fn rows_page(&self, q: &PageQuery) -> Result<Page, Refusal> {
        if !q.scope.is_empty() && q.scope != "all" {
            return Err(refuse(
                kinds::UNKNOWN_SCOPE,
                "the rows of this module have the scope \"all\" (or none)",
            ));
        }
        let skip = match q.cursor.trim() {
            "" => 0,
            c => c.parse::<usize>().map_err(|_| {
                refuse(
                    kinds::BAD_ARGUMENTS,
                    "cursor: is the cursor of a page before",
                )
            })?,
        };
        let listed = self
            .recipes
            .list(PageRequest {
                skip,
                take: self.limits.page.of(q.limit),
            })
            .await
            .map_err(|e| refusal_of(&e))?;
        let next = skip + listed.items.len();
        let mut page = Page::default();
        page.records = listed.items.iter().map(row).collect();
        page.total = Some(listed.total as u64);
        if next < listed.total {
            page.next = next.to_string();
        }
        Ok(page)
    }

    /// One recipe: as written, or for the servings the scope names.
    async fn record_page(&self, scope: &str) -> Result<Page, Refusal> {
        let wanted = RecipeScope::parse(scope)?;
        let view = match wanted.servings {
            None => whole(
                &self
                    .recipes
                    .get(&wanted.id)
                    .await
                    .map_err(|e| refusal_of(&e))?,
            ),
            Some(servings) => scaled(
                &self
                    .recipes
                    .scale(&wanted.id, servings)
                    .await
                    .map_err(|e| refusal_of(&e))?,
            ),
        };
        let mut page = Page::default();
        page.records = vec![view];
        page.total = Some(1);
        Ok(page)
    }
}

impl<R: Recipes + 'static> ModuleRead for RecipeCore<R> {
    fn level(&self) -> u32 {
        LEVEL
    }

    fn provider(&self) -> &str {
        PROVIDER
    }

    fn rules(&self) -> &dyn RightsRules {
        self.rules.as_ref()
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        let Some(form) = served(&q.form) else {
            return Err(refuse(
                kinds::UNKNOWN_FORM,
                "this module draws rows@1.0.0 and single-record@1.2.0",
            ));
        };
        if self.rules.hidden(cx, "", "").is_some() {
            return Ok(Page::default());
        }
        match form {
            Served::Rows => self.rows_page(&q).await,
            Served::Record => self.record_page(&q.scope).await,
        }
    }

    async fn blob(&self, _cx: &Context, _record: &str, _field: &str) -> Result<Blob, Refusal> {
        Err(refuse(
            kinds::UNSUPPORTED,
            "this module has no image or file field yet",
        ))
    }

    async fn changes(&self, _cx: &Context, _q: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    fn feed(&self, _sink: ChangeFeed) {
        // Nothing changes yet, so there is no change feed.
    }
}

impl<R: Recipes + 'static> ModuleCore for RecipeCore<R> {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let c = &sent.command().what;
        match c.command.as_str() {
            COMMAND_LIST => self.list(c).await,
            COMMAND_GET => self.get(c).await,
            COMMAND_SCALE => self.scale(c).await,
            other => Err(refuse(
                kinds::UNKNOWN_COMMAND,
                format!("no command {other:?}"),
            )),
        }
    }

    /// No command of this module changes anything, so none can be taken back.
    async fn revert(
        &self,
        _cleared: ClearedRevert<'_>,
        _step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        Err(refuse(
            kinds::NOT_REVERTIBLE,
            "no command of this module changes anything yet",
        ))
    }

    /// No change is recorded with its command: `None` for every change and every caller.
    async fn command_of(&self, _cx: &Context, _change: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
