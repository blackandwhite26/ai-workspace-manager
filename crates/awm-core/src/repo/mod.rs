//! The only layer that issues SQL. Functions take a connection (or transaction) so services
//! decide transaction boundaries.
pub mod activity;
pub mod notes;
pub mod overview;
pub mod projects;
pub mod providers;
pub mod settings;
pub mod workspaces;
