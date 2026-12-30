//! Shared runtime primitives independent of HTTP, gRPC and database drivers.
pub mod channel;
mod lifecycle;
pub mod listeners;
mod task_manager;

pub use lifecycle::{Shutdown, supervise};
pub use task_manager::TaskManager;
