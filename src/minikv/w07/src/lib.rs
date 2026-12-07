//! minikv 0.7 -- 7주차: 오류 처리 (마일스톤 1)
pub mod command;
pub mod error;
pub mod store;

pub use command::{parse, Command};
pub use error::KvError;
pub use store::Store;

pub const VERSION: &str = "0.7.0";
