//! The words of the data files that name something of fs-kernel-types.
//!
//! Pattern: Registry (one place) - the rounding modes are a closed set of the foreign type `Rounding`; the one table from word to
//! mode stands here and nowhere else, so data files say "half-even", never a number.

use fs_kernel_types::Rounding;

use crate::RecipeProblem;

const MODES: [(&str, Rounding); 6] = [
    ("down", Rounding::Down),
    ("up", Rounding::Up),
    ("floor", Rounding::Floor),
    ("ceiling", Rounding::Ceiling),
    ("half-up", Rounding::HalfUp),
    ("half-even", Rounding::HalfEven),
];

/// The rounding mode a data file names.
pub(crate) fn rounding(word: &str) -> Result<Rounding, RecipeProblem> {
    MODES
        .iter()
        .find(|(known, _)| *known == word)
        .map(|(_, mode)| *mode)
        .ok_or_else(|| RecipeProblem::Data(format!("unknown rounding \"{word}\"")))
}

/// A data file that does not read, as the problem of the module.
pub(crate) fn unreadable(what: &str, why: impl std::fmt::Display) -> RecipeProblem {
    RecipeProblem::Data(format!("{what}: {why}"))
}
