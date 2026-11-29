//! 6주차 2.1 -- 라이브러리 크레이트: 프로그램의 본체는 여기에 둔다.
//! src/main.rs (바이너리 크레이트)는 `minikv::...` 로 이 라이브러리를 쓴다.

pub mod command; // src/command.rs
pub mod store; // src/store.rs

// 자주 쓰는 이름을 크레이트 루트에서 바로 쓸 수 있게 다시 내보낸다.
pub use command::{parse, Command};
pub use store::Store;

pub const VERSION: &str = "0.6.0";
