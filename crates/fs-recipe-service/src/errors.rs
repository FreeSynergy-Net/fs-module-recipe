//! A refusal of the store as the refusal of the contract.
//!
//! Pattern: Adapter - a `RecipeProblem` of the module as the `Refusal` of the module contract, each with its status and reason.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::module::kinds;
use fs_recipe_module::RecipeProblem;

use crate::forms::refuse;

/// The refusal for a problem of the module.
#[must_use]
pub(crate) fn refusal_of(why: &RecipeProblem) -> Refusal {
    match why {
        RecipeProblem::NotFound(id) => refuse(kinds::UNKNOWN_RECORD, format!("no recipe {id}")),
        RecipeProblem::ServingsNotPositive => refuse(kinds::REJECTED, why.to_string()),
        RecipeProblem::Unavailable(_) | RecipeProblem::Data(_) => {
            refuse(kinds::INTERNAL, why.to_string())
        }
        _ => refuse(kinds::INTERNAL, "the module failed"),
    }
}
