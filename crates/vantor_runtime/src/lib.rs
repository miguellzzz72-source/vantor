//! Shared runtime primitives independent of HTTP, gRPC and database drivers.
mod lifecycle;
pub mod listeners;
mod task_manager;

pub use lifecycle::{Shutdown, supervise};
pub use task_manager::TaskManager;
