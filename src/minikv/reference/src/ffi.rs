//! 15주차: unsafe와 FFI.
use std::ffi::{CStr, c_char};

unsafe extern "C" {
    // C 표준 라이브러리. abs는 어떤 i32에도 안전하므로 safe로 선언한다.
    safe fn abs(input: i32) -> i32;
    fn strlen(s: *const c_char) -> usize;
    // csrc/checksum.c
    fn kv_checksum(data: *const u8, len: usize) -> u32;
}

pub fn c_abs(n: i32) -> i32 {
    abs(n)
}

pub fn c_strlen(s: &CStr) -> usize {
    // SAFETY: CStr은 NUL로 끝나는 유효한 문자열임을 보장한다.
    unsafe { strlen(s.as_ptr()) }
}

/// 안전한 래퍼: 슬라이스를 (포인터, 길이)로 넘긴다.
pub fn checksum(data: &[u8]) -> u32 {
    // SAFETY: data.as_ptr()는 data.len()바이트 동안 유효하고, C 함수는 읽기만 한다.
    unsafe { kv_checksum(data.as_ptr(), data.len()) }
}

/// C에서 부를 수 있게 내보내는 함수.
#[unsafe(no_mangle)]
pub extern "C" fn minikv_version_major() -> u32 {
    0
}

/// 안전한 코드로는 쓸 수 없는(E0499) 함수를 unsafe로 구현하고 안전한 API로 감싼다.
pub fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();
    assert!(mid <= len);
    // SAFETY: mid <= len이므로 두 구간 [0, mid)와 [mid, len)은 겹치지 않고 모두 유효하다.
    unsafe {
        (std::slice::from_raw_parts_mut(ptr, mid), std::slice::from_raw_parts_mut(ptr.add(mid), len - mid))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_into_c() {
        assert_eq!(c_abs(-3), 3);
        assert_eq!(c_strlen(c"minikv"), 6);
        assert_eq!(checksum(b"Wikipedia"), 0x11E6_0398); // Adler-32 표준 예
        assert_eq!(minikv_version_major(), 0);
    }

    #[test]
    fn split_gives_two_disjoint_halves() {
        let mut v = [1, 2, 3, 4, 5];
        let (a, b) = split_at_mut(&mut v, 2);
        a[0] = 10;
        b[0] = 30;
        assert_eq!(v, [10, 2, 30, 4, 5]);
    }
}
