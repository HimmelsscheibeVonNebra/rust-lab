// E0603: 모듈 안의 항목은 기본이 비공개다. Store 에 pub 이 없다.
// 고치기: `pub struct Store;`
mod store {
    struct Store;
    impl Store {
        pub fn new() -> Store {
            Store
        }
    }
}
fn main() {
    let _s = store::Store::new();
}
