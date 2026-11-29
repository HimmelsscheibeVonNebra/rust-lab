//! minikv: 한 학기 동안 키우는 키-값 저장소 (9~15주차의 내용이 모두 들어간 완성 참고본).
pub mod command;
pub mod engine;
pub mod error;
pub mod ffi;
pub mod filter;
pub mod pool;
pub mod recent;
pub mod store;

pub use command::Command;
pub use engine::{Engine, Reply};
pub use error::{KvError, ParseError};
pub use store::{FileStore, MemStore, Storage};

/// 테스트에서 저장소를 한 줄로 채우는 매크로.
///
/// ```
/// use minikv::{kv, Storage};
/// let store = kv! { "name" => "Alice", "lang" => "Rust" };
/// assert_eq!(store.get("lang"), Some("Rust".to_string()));
/// ```
#[macro_export]
macro_rules! kv {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut store = $crate::store::MemStore::default();
        $( $crate::store::Storage::set(&mut store, $k.to_string(), $v.to_string()).unwrap(); )*
        store
    }};
}
