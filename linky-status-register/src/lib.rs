pub mod errors;
pub mod model;
mod parsing;

pub use errors::StatusRegisterError;
pub use model::LinkyStatus;

#[cfg(test)]
mod functional_tests;
