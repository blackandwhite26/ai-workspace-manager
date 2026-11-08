//! Domain logic and persistence. Kept free of Tauri so it is fast to build and test.
//! The desktop process is the only writer of the database (see docs/ARCHITECTURE.md).

pub mod db;
pub mod error;
pub mod migrations;
pub mod store;

pub use error::{CoreError, CoreResult};
pub use store::{Store, StoreInfo};
