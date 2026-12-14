//! What the module says about itself, and the refusals it speaks.
//!
//! Pattern: Adapter - the names of `catalog/forms.json` and `catalog/commands.json` as constants, and the `Refusal` of the module
//! contract (`fs_kernel_interfaces::module`) as one function; the wrapper adds the prefix `form-source-`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::forms::parse_key;
use fs_kernel_interfaces::module::{NamedKind, Refusal};

/// Who the service says it is in `hello`: the module name and the contract.
pub const PROVIDER: &str = "recipe";
/// The module name of the socket and the data folder (`recipe.sock`).
pub const PROGRAM: &str = "recipe";
/// The level of `FormSource` this core says: 1 = page and invoke (nothing is logged for taking back yet).
pub const LEVEL: u32 = 1;
/// The list of recipes; `catalog/forms.json` declares it as `1.0.0`.
pub const FORM_ROWS: &str = "rows@1.0.0";
/// One recipe as a whole (scope = its id, or `<id>@<servings>` for other servings); declared as `1.2.0`.
pub const FORM_RECORD: &str = "single-record@1.2.0";
/// `recipe.list`: the recipes, paged.
pub const COMMAND_LIST: &str = "recipe.list";
/// `recipe.get`: one recipe by id (read).
pub const COMMAND_GET: &str = "recipe.get";
/// `recipe.scale`: one recipe for other servings (read).
pub const COMMAND_SCALE: &str = "recipe.scale";

/// Which of its forms a key names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Served {
    /// `rows@1.0`: the list.
    Rows,
    /// `single-record@1.2`: one recipe.
    Record,
}

/// The form a key `name@x.y` or `name@x.y.z` names (the patch does not count), if this module draws it.
pub(crate) fn served(form: &str) -> Option<Served> {
    let (name, v) = parse_key(form)?;
    match (name, v.major, v.minor) {
        ("rows", 1, 0) => Some(Served::Rows),
        ("single-record", 1, 2) => Some(Served::Record),
        _ => None,
    }
}

/// A refusal of `kind` with a reason for people (the status is the kind's).
pub(crate) fn refuse(kind: &'static NamedKind, detail: impl AsRef<str>) -> Refusal {
    Refusal::saying(&kind, detail.as_ref())
}
