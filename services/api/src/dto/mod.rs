//! Request/response DTOs for the public API. Serde types only — validation
//! of user-controlled fields happens here or in `utils::validation`.

pub mod auth;
pub mod token;
