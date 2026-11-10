//! Domain logic and persistence. Kept free of Tauri so it is fast to build and test.
//! The desktop process is the only writer of the database (see docs/ARCHITECTURE.md).

pub mod chrome;
pub mod clock;
pub mod db;
pub mod domain;
pub mod error;
pub mod fixtures;
pub mod ids;
pub mod logging;
pub mod migrations;
pub mod repo;
pub mod service;
pub mod store;
pub mod validation;

pub use error::{CoreError, CoreResult};
pub use store::{Store, StoreInfo};
