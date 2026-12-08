# Rust Lab — 작업 기록 (lab-kit 재구성 + 소스 분석)

> 이 파일은 작업 중 언제든 참고·이어서 작업할 수 있는 기록이다. 끝낸 일은 날짜와 함께 적는다.
> 규칙: 커밋·푸시 없음. `images/`는 꼭 필요할 때만 다시 묶는다. 키트(`~/lectures/lab-kit`)는 읽기 전용.

## 환경 (2026-12-05 00:53 경로 정리 — 재부팅으로 `/tmp` 가 사라진 뒤)

> **경로 변경**: 아래 2026-12-04 기록의 `/tmp/zc-scratch/rust/…` 은 전부 없어졌다(재부팅). 그 자리는 지금 `~/.cache/lab-kit-scratch/rust/` 이다.
> 살아남은 것: 이 저장소의 추적되지 않은 파일들(`analysis/w01.json`·`w03.json`, `src/` 111개, `src.manifest.json`, `scripts/curate-src.py`, `docs/WORKLOG.md`).
> 사라진 것: 내려받은 `rust-src-1.97.1.tar.xz`, 푼 것, 실험 스크립트, `baseline-smoke.log`.

- SITE: `~/lectures/rust_lang/rust-lab/` (git `bbc1a80 init`; 그 위에 추적되지 않은 파일이 있음 — 커밋·푸시 없음)
- scratch: `~/.cache/lab-kit-scratch/rust/`
  - `dl/rust-src/`     내려받은 `rust-src-1.97.1.tar.xz` (+ `.sha256`)
  - `dl/rust-src-x/`   푀 것 → `rust-src-1.97.1/rust-src/lib/rustlib/src/rust/library/`
  - `scripts/`         내 실험 스크립트
  - `logs/`            시험 로그
- 로컬 서버 포트: 8134
- 키트 준비 표시: `~/lectures/lab-kit/KIT_READY` — **있음** (2026-12-05 00:44:31, fixture·fixture-screen 시험 통과 상태)

## Phase A — A1 기준선 (2026-12-04 16:44~16:48, 실제 실행)

`node tests/smoke-test.mjs` (옛 테스트, Node v86 헤드리스):

```
boot 7.5s
PASS  user and home  (0.1s)
PASS  rustc  (4.4s)
PASS  cargo  (2.2s)
PASS  rustc hello.rs  (30.5s)
PASS  grades.rs writes a file  (23.1s)
PASS  cargo new + run  (13.9s)
PASS  cargo test  (12.8s)
PASS  panic shows file:line  (6.1s)
PASS  gcc (the linker; C for the FFI lab)  (4.6s)
PASS  upload directory  (0.1s)
PASS  no network: cargo fails fast  (0.8s)
all passed      (총 1분 47초)
```

- 로그: `/tmp/zc-scratch/rust/baseline-smoke.log` — **사라짐**(/tmp). 위 숫자가 남은 전부다. 다시 재면 `logs/` 에 보관한다.
- 게스트 안 `rustc -V` 의 정확한 문자열은 smoke 테스트가 "rustc 1."만 확인한다. 정확한 값은 아래 A2b 실험에서 확인한다.

## Phase A — A2 표준 라이브러리 소스

- `https://static.rust-lang.org/dist/rust-src-1.97.1.tar.xz` (5,660,384 바이트) 를 scratch에 내려받음.
  sha256 `e9a1e616d04c6845895c827a178b9227f7c7199f3f4a80af81ab3aff7b80156b` — 공식 `.sha256` 과 일치.
- 푼 결과 `version` = `1.97.1 (8bab26f4f 2026-07-14)`, `git-commit-hash` = `8bab26f4f68e0e26f0bb7960be334d5b520ea452` (40바이트, `od -c`로 확인).
- 소스는 `rust-src-1.97.1/rust-src/lib/rustlib/src/rust/library/` 아래 (`core/ alloc/ std/ …`, .rs 2,874개, 80MB).
- rustup 설치(`~/.rustup`, `~/.cargo`)는 건드리지 않았다.

## Phase A — A2 재확인 (2026-12-05 00:53~00:58, 인수 작업)

- rust-src 1.97.1 을 다시 내려받음(5,660,384 바이트, 0.4초). sha256 `e9a1e616d04c6845895c827a178b9227f7c7199f3f4a80af81ab3aff7b80156b` — 공식 `.sha256` 과 일치.
- 아카이브 점검 뒤(`rust-src-1.97.1/` 한 가지 최상위, 절대 경로·`..`·심볼릭 링크 없음, 4,488 항목) 빈 디렉터리 `dl/rust-src-x/` 에 풀음.
  `version` = `1.97.1 (8bab26f4f 2026-07-14)`, `git-commit-hash` = `8bab26f4f68e0e26f0bb7960be334d5b520ea452`, library 아래 `.rs` 2,874개 — 12-04 기록과 같다.
- `python3 -I scripts/curate-src.py <푼 곳> --check` → **111개 파일 전부 바이트 단위로 동일**(표준 라이브러리 80 + 수업 코드 28 + 라이선스 3), 98,493줄, 3,532,833 바이트, 종료 코드 0.
  → 살아남은 `src/` 는 공식 1.97.1 소스 그대로다. 다시 큐레이션할 필요 없음.

## Phase B — B0 페이지 층: site.json · kit-sync · 게스트 확인 (2026-12-05 00:53~01:05)

- `site.json` 새로 씀(옛 생성기의 `js/lab.js`·`tests/guest.mjs` 설정을 키트 §3.2 로 옮김):
  메모리 512MB, serial, `images/bzImage` + `images/rootfs.cpio.gz`, cmdline `console=ttyS0 rdinit=/init loglevel=1`,
  `dirArg: "lab.dir={dir}"`, 9p `images/9p/fs.json` + `images/9p/base/`, `ready: "Lab -- "`(게스트 배너 `Rust Lab -- 1.97.1`),
  `prompt: "student@rust-lab:[^\\n]*\\$ $"`, `langs: ["ko"]`(영어 오버레이가 없어 전환 단추 없음), 테마 rust 주황.
- `sh lab-kit/kit-sync.sh $SITE` → `css/ js/ build/ bios/ vendor/ scripts/{gen-pages,gen-src-index,serve,pages-check}.mjs/py tests/` 복사.
  복사 뒤 키트와 `diff -rq`/`cmp` 로 전부 동일 확인. `git status`: ` M css/style.css js/lab.js js/lang.js scripts/gen-pages.mjs tests/{examples-test,guest}.mjs`,
  `?? js/codeview.js js/vm.js scripts/{gen-src-index.py,pages-check.mjs,serve.py} tests/{boot-test,pages-test}.mjs .nojekyll site.json`.
  옛 생성器는 `git show bbc1a80:scripts/gen-pages.mjs` 로 꺼낼 수 있다(setup.html 내용이 그 안에 있다).
- **게스트가 실제로 보고하는 값** (`scratch/scripts/probe-guest.mjs`, 사이트의 `tests/guest.mjs` 로 부팅, 로그 `scratch/logs/probe-toolchain.log`·`probe-sysroot.log`):
  - 부팅 5.7 s / 5.6 s (두 번)
  - `rustc -V` → `rustc 1.97.1 (8bab26f4f 2026-07-14) (built from a source tarball)`
  - `rustc --version --verbose` → `commit-hash: 8bab26f4f68e0e26f0bb7960be334d5b520ea452`, `host: i686-unknown-linux-gnu`, `LLVM version: 22.1.6`
  - `rustc --print sysroot` → `/mnt/9p/u/usr/lib/rust-1.97`
  - `cargo -V` → `cargo 1.97.1 (c980f4866 2026-06-30) (built from a source tarball)`, `rustdoc --version` → `rustdoc 1.97.1 (8bab26f4f …)`
  - `gcc --version` → `gcc (Ubuntu 15.3.0-4ubuntu1) 15.3.0`, `gcc -dumpmachine` → `i686-linux-gnu`, `ld` → GNU ld 2.47
  - `uname -a` → `Linux rust-lab 6.12.40-kernellab … i686 Linux`; `rustc --print cfg` → `panic="unwind"`, `debug_assertions`
  - sysroot 의 `lib/rustlib/i686-unknown-linux-gnu/lib`: 55개 파일, `libcore-0e0d7171….rlib` `liballoc-21707f5c….rlib` `libstd-8460f854….rlib` + `libstd-….so`(동적 링크용). `lib/rustlib/src` 는 **없다**(Ubuntu 패키지에 소스 없음).
  - `Vec::push_mut`(1.95 에 더해짐)이 미리 빌드된 std 에 있음(경고 `unused_must_use` 와 함께 컴파일됨, 20.7 s) → 미리 빌드된 std 도 1.97.1 계열.
  - **결론**: 컴파일러의 commit-hash = rust-src 1.97.1 의 git-commit-hash. 분석 대상 `src/` 가 예제를 컴파일하는 컴파일러의 소스 버전과 정확히 같다.
  - 빈 `Vec<i32>` 의 `as_ptr()` → `0x4`(할당 없음, 정렬 크기의 dangling 포인터).

- **키트 결함 1** (`docs/kit-issues.md`): `gen-src-index.py` 가 `pub const trait`·`pub unsafe trait`·`pub auto trait`·`pub macro` 를 심볼로 보지 못하고,
  `pub const trait X` 를 `trait` 라는 가짜 상수로 기록함(가짜 `trait` 정의 32곳, `unsafe` 2곳). 사이트 복사본을 패치(키트는 안 건드림).
  심볼 1892 → 1973(`src/` 111개 기준). 처음 `gen-pages` 는 `FromStr`·`Drop`·`Clone` 이 인덱스에 없어 3개 문제로 멈췄다가 패치 뒤 통과.
- `src.manifest.json` 에 `std/core/src/ops/arith.rs`(Add·AddAssign)·`std/core/src/primitive_docs.rs`(기본 타입 문서) 추가 →
  `curate-src.py` 로 복사 → `--check` **113개 전부 동일**(표준 라이브러리 82 + 수업 코드 28 + 라이선스 3), 101,490줄, 3,639,878 바이트.
  `src-index.json`: **110 파일, 2,027 심볼, 678 KB** (3 MB 미만).
- `node scripts/gen-pages.mjs` → `generated 9 pages: 7 chapter pages from 7 classes (28 examples, 17 source-analysis items, 108 source files), playground.html, index.html`
  + `link check: every local link, example id and excerpt resolves` (w01 8항목·w03 9항목만 있던 상태).
- `tests/boot.json` 새로 씀(게스트가 실제로 보고한 값: `rustc -V`, commit-hash, sysroot, `cargo -V`, gcc, uname, `rustc hello.rs`, `Vec::push_mut`).
- **`node tests/examples-test.mjs` (전체)**: `28 examples: 28 passed, 0 manual (not run), 0 failed`, 종료 코드 0, 약 19분(01:05~01:24).
  부팅 w01 6.6s / w02 6.1 / w03 6.6 / w04 6.4 / w05 8.8 / w06 7.2 / w07 6.8. 기록 `tests/out/w0*.log`(사본: `scratch/logs/`).
  수집한 실제 출력: w02 s2_add 디버그 `panicked at src/bin/s2_add.rs:18:24: attempt to add with overflow`, 릴리스 `u8: 0`;
  w04 s4_slices boundary `end byte index 1 is not a char boundary; it is inside '홍' (bytes 0..3 of string)`.
- 오버플로 실험(`scratch/logs/probe-overflow.log`): `RUSTFLAGS="-C overflow-checks=on" cargo run --release --bin s2_add` → **릴리스에서도 같은 패닉**.
  → debug/release 차이는 `debug_assertions` 그 자체가 아니라 프로필의 `overflow-checks` 스위치다(`#[rustc_inherit_overflow_checks]`).
  리터럴 상수로 쓴 `255u8 + 1` 은 컴파일조차 안 된다(`arithmetic_overflow` lint, deny 기본값).

## Phase B — B1 소스 분석 중 발견한 것들 (2026-12-05 01:25~01:55)

- **백트레이스 공백(7주차 2.1)**: 기록 `tests/out/w07.log` 를 보니 `RUST_BACKTRACE=1 cargo run -q --bin panic_points parse` 가
  `stack backtrace:` 줄만 찍고 **프레임이 하나도 없다**(안내 줄 `note: Some details are omitted, run with RUST_BACKTRACE=full …` 만). 예제 설명은
  "패닉까지의 호출 경로를 보여 줍니다"라고 적고 있어 **실제 출력과 다르다**.
  - 원인(소스로 확인): `std/std/src/sys/backtrace.rs` 88–104행 — 짧은 백트레이스는 심볼 이름에 `__rust_end_short_backtrace` 가 들어 있는 프레임을
    만나야 `print = true` 가 된다. 그 함수는 `std/std/src/panicking.rs` 689행(`begin_panic_handler`)에서 불린다.
  - `readelf -S libstd-8460f8545661661c.so` → `.symtab`·`.strtab` 없음(`.gnu_debuglink` 만 있음). 배포판 패키지가 심볼을 떼어 낸 상태.
    `nm -D` 로는 `__rust_end_short_backtrace` 의 **`begin_panic` 클로저용 인스턴스 하나만** 보인다. 예제의 패닉은 `begin_panic_handler` 쪽 인스턴스를
    지나는데 그것은 지역 심볼이라 이름을 잃었고 → 전체 백트레이스에서 6·7번 프레임이 `<unknown>` → 필터가 시작되지 않는다.
  - 실험(`scratch/logs/probe-sym.log`): `RUST_BACKTRACE=full cargo run -q --bin panic_points parse` → 프레임 23개, 이름 있음:
    `panic_points::main`(12) → `Result::expect`(11) → `core::result::unwrap_failed`(10) → `core::panicking::panic_fmt`(9) → `rust_begin_unwind`(8) →
    `<unknown>`(6,7) → `panic_with_hook`(5) → `default_hook`(4) … `lang_start`(17) → `main`(18) → `__libc_start_main` → `_start`.
  - 실험: `RUSTFLAGS="-C prefer-dynamic=no" RUST_BACKTRACE=1 cargo run -q --bin panic_points parse` (std 정적 링크, 빌드 다시 134초) →
    짧은 백트레이스가 **정상 출력**: `rust_begin_unwind / panic_fmt / unwrap_failed / Result::expect / panic_points::main / FnOnce::call_once`.
  - 결정: 이미지는 그대로 둔다(동적 링크는 옛 설계의 속도 선택; 고치려면 기본 링크 방식을 바꿔야 하고 링크가 수 초 느려진다 → 사용자 결정 사항).
    예제 2.1의 단계를 고친다: `=1` 단계의 설명을 사실대로 바꾸고, `RUST_BACKTRACE=full` 단추와 정적 링크 단계를 더한다.
- 오버플로 스위치 실험(`scratch/logs/probe-overflow2.log`): `rustc m.rs`(기본) → 패닉(exit 101), `-C overflow-checks=off` → `u8: 0`,
  `-C opt-level=3 -C debug-assertions=off` → `u8: 0`, 여기에 `-C overflow-checks=on` → 패닉. debug/release 차이는 정확히 이 옵션 하나다.
- 상수 `255u8 + 1` 은 컴파일 자체가 안 된다: `error: this arithmetic operation will overflow` (`arithmetic_overflow` lint, deny 기본값). 예제는 `parse` 라 런타임에 넘친다.

(이 아래에 진행 상황을 계속 적는다.)

## Phase B — B2 7주차 예제 2.1 백트레이스 단계 고침 (2026-12-05 13:24~13:36)

- `examples-meta/w07.json` 예제 `s1_panic_points`: `RUST_BACKTRACE=1` 단계의 설명을 실제 출력대로 바꾸고(프레임이 비어 있다),
  `RUST_BACKTRACE=full` 단계와 `RUSTFLAGS="-C prefer-dynamic=no" RUST_BACKTRACE=1` 단계를 더함. `expect` 에 `stack backtrace:`·`unwrap_failed`·
  `panic_points::main`·`<fn() as core::ops::function::FnOnce<()>>::call_once` 추가.
- `node tests/examples-test.mjs w07` (13:30~13:34, 직접 실행): 부팅 8.1s, **4 examples: 4 passed, 0 failed**, 종료 코드 0.
  기록 `tests/out/w07.log`(사본 `scratch/logs/w07.log`): `=full` → 프레임 23개(`default_hook`·`panic_with_hook`·`<unknown>` 2개·`rust_begin_unwind`·`panic_fmt` …),
  정적 링크 → 짧은 백트레이스 6프레임 정상. 다른 클래스(w01–w06) 단계는 바꾸지 않았으므로 다시 실행하지 않음(01:05~01:24 의 28/28 기록 그대로).
- 도구: `scratch/scripts/show.py FILE FROM-TO` (줄 번호 + 문서 주석 제외 출력).
- 다음: `analysis/w05·w06·w07.json`.

## Phase B — B3 소스 분석 w05·w06·w07 (2026-12-05 13:38~13:58)

- 새로 씀: `analysis/w05.json` 9항목, `w06.json` 9항목, `w07.json` 11항목 (w01 8·w02 16·w03 9·w04 … 그대로). 모두 `src/` 1.97.1 의 실제 줄 번호.
  줄 번호는 `scratch/scripts/show.py` 로 직접 확인하고 쓴 항목만 근거로 삼았다.
  - w05: Option 열거형, unwrap→unwrap_failed, unwrap_or, derive(Debug)→debug_struct, {:#?}=alternate(), Vec::push/len, impl_eq!(String/str), Display for String, ToString
  - w06: 프렐류드(v1.rs 181-190), HashMap 정의, insert→Option<V>, keys/iter, str::len(바이트), Chars::next/count, sort=stable_sort, collect→FromIterator, assert_eq!
  - w07: Result, expect→unwrap_failed, ?=FromResidual→From::from, panic_bounds_check, 짧은 백트레이스 필터(sys/backtrace.rs 70-104),
    begin_panic_handler의 __rust_end_short_backtrace 감싸기, Error::source, From/Into, ParseIntError, fs::read_to_string/File::create, str::lines 반복자
- 사실 확인 중 고친 것: w07 `load` 는 `BufRead::lines`가 아니라 `fs::read_to_string` + `str::lines()` 임을 `course/w07/src/store.rs` 55–57행에서 확인 → 항목을 `core/str/iter.rs` 1162-188 로 바꿈.
  `save`는 `fs::write`가 아니라 `File::create` + `writeln!` → 항목 본문 accordingly. w06 프렐류드 항목의 심볼 `Box` 는 인덱스에 없어 글에서만 언급.
- `node scripts/gen-pages.mjs` → `generated 9 pages: 7 chapter pages from 7 classes (28 examples, 80 source-analysis items, 112 source files)`,
  `link check: every local link, example id and excerpt resolves`.
- `node tests/pages-test.mjs` (13:58, 직접 실행) → `pages-test: every local link, example id, symbol and excerpt resolves`, 종료 코드 0.
- 다음: README, .gitignore, 브라우저 확인.

## Phase B — B4 README · .gitignore · 브라우저 확인 (2026-12-05 13:59~14:09)

- **브라우저 확인이 잡은 내 잘못(14:02~14:03)**: w07.json 항목을 고칠 때 인덱스를 하나 틀려(11항목 중 9·10·11번),
  9번(ParseIntError)의 자리에 fs 항목의 제목·본문을 덮어썼고 파일·줄은 `num/error.rs 74-107` 로 남았으며, 옛 `BufRead::lines` 항목이 그대로 남아 있었다.
  **생성기와 pages-test 는 통과했다** — 둘 다 "파일·줄 범위·심볼이 있는가"만 검사하고 "본문이 그 파일을 설명하는가"는 검사하지 못한다.
  실제 페이지(7주차 소스 분석 11개 항목)를 브라우저에서 봤더니 "fs::read_to_string" 제목 아래 발췌가 `74–107` 인 것을 보고 발견 →
  항목 순서를 바로잡아 다시 생성(14:03:10): … 8 ParseIntError(num/error.rs 74-107), 9 fs(fs.rs 383-393), 10 str Lines(core/str/iter.rs 1162-1182).
  `gen-pages` + `pages-test` 다시 통과. **교훈: analysis/*.json 을 고친 뒤에는 생성된 페이지의 항목 제목↔발췌 줄 범위를 눈으로 한 번 볼 것.**
- `README.md` 전면 다시 씀(한국어): 무엇인가, 로컬에서 열기, 주차별 페이지 구성, 저장소 구성, 게스트 환경(실제 보고값 표), 속도,
  알려진 특성(짧은 백트레이스), 내용 고치기(예제·강의·소스 분석), 이미지·소스 다시 만들기, 이미지 크기, 테스트, 검증 범위, 출처와 라이선스.
  - 이미지 크기(실측): `bzImage` 4,063,744 B, `rootfs.cpio.gz` 5,070,989 B, `base.cpio.gz` 5,054,007 B, `images/9p/` 162 MB·2,256 조각,
    `build/` 2.7 MB, `bios/` 168 KB, `src/` 4.0 MB, `src-index.json` 697 KB.
  - 라이선스: 저장소에 본문이 있는 것(v86 BSD-2-Clause `build/LICENSE.v86`, xterm.js MIT `vendor/xterm/LICENSE`, Rust 표준 라이브러리 MIT OR Apache-2.0
    `src/std/LICENSE-*`·`COPYRIGHT`, v86 9p 도구 `scripts/v86/LICENSE`)과 **본문이 없는 것**(SeaBIOS LGPL-3.0, Linux GPL-2.0, Ubuntu 패키지의 rustc·cargo·GCC,
    Alpine의 musl·BusyBox·nano)을 구분해 적었다. 패키지 저작권 파일은 이번 실행에서 대조하지 못했다(솔직하게 명시).
    → 다음agent 할 일(선택): `bios/` 에 SeaBIOS 라이선스 본문 추가, `.build` 를 다시 만들 때 Ubuntu 패키지의 `copyright` 파일 보관.
- `.gitignore`: `tests/out/`, `.build/`, `target/`, `*.log`, `__pycache__/`, `.scratch/` 등. `git ls-files` 에 `.log` 는 없음.
- **브라우저 확인(14:01~14:07, ZCode 내장 Chromium 1280×900, 탭 1개 — 열었고 닫았음)**:
  - `http://127.0.0.1:8134/w07/index.html` 부팅: 터미널에 `Rust Lab -- rustc 1.97.1   /home/student/w07` + 프롬프트. 스크린샷 `docs/screenshots/w07-boot.png`.
  - ▶ 단계 `cargo run -q --bin panic_points unwrap` 클릭 → 명령이 터미널에 입력되고, 약 1분 뒤
    `thread 'main' (76) panicked at src/bin/panic_points.rs:13:34:` / `called `Option::unwrap()` on a `None` value` / `note: run with RUST_BACKTRACE=1 …` + 프롬프트 복귀.
    스크린샷 `w07-run-unwrap.png`. 단계 목록에 새 단계 4·5·6(RUST_BACKTRACE=1 / =full / prefer-dynamic=no)의 설명이 보임.
  - 소스 분석 5번 발췌(`sys/backtrace.rs` 70–104)를 펼쳐 실제 줄 번호와 심볼 링크(`print`) 확인. 스크린샷 `w07-analysis.png`.
  - 확인하지 않은 것: 6번 단계(정적 링크, 약 2분)와 다른 주차 페이지는 브라우저에서 돌리지 않음(Node 쪽 examples-test 로만 확인). Firefox·Safari·GitHub Pages 미확인.
  - 브라우저의 "제어된 탭" 목록에 다른 사이트 탭(Linux Lab, :8132)이 하나 보였으나 건드리지 않았고, 내 탭(id `…deb9a22f…`)만 닫았다.
- 서버(`scripts/serve.py 8134`)는 확인 뒤 종료(포트 8134 닫힘 확인). git 커밋·푸시 없음.
- **다음agent 할 일**: (1) w01–w04 분석 항목도 제목↔발췌 눈검사, (2) w05·w06 페이지 브라우저 확인, (3) 분석 깊이 더하기(w03·w04 항목 수 확인),
  (4) 사용자 결정: 동적 링크 libstd 기본 방식 유지 여부(짧은 백트레이스 문제).

## 교정 읽기 (2026-12-07~08)

소스 분석 항목을 원본 소스와 대조한 기록이다. 항목 번호는 0부터, “발췌 N-M”은 `lines` 필드다.
`analysis/` w01–w07 80항목을 모두 보고 39건을 고쳤다(w07 은 11항목 15건). `analysis/w07.json` 의 `intro` 도 1건(`fs::write`→`File::create`: 예제의 `save` 가 쓰는 것이고 [9] 항목이 읽는 것이다). `class-notes/` 7개 파일의 코드 인용을 대조해 2건을 고쳤다(w03 의 `Vec::push(line)`→`history.push(line)`, w04 의 강조 칸 속 백틱). 다 보았다. 확인 못 한 것: 게스트 실행 관찰(`RUST_BACKTRACE` 프레임 수, `prefer-dynamic=no` 결과).

- analysis/w01.json 8항목 검사, 2건 고침 — [0] 발췌 119-148→99-148(해설이 읽는 잠금 주석 포함), [2] 발췌 197-211→152-211(lang_start_internal 포함) | 검증: gen-pages·pages-test 통과 | 의문: 없음(교차 참조 줄 번호 _print 1275–1277, Ord cmp 2006–2013, FromStr 883/886/908, from_str_int_impl 1585, read_line 2625–2630 모두 맞음)
- analysis/w02.json 16항목 검사, 2건 고침 — [0] symbols 에서 발췌 밖 MIN 제거, [2] symbols 에서 발췌 밖 AddAssign·add_assign·add_assign_impl 제거 | 검증: gen-pages·pages-test 통과 | 의문: 없음
- analysis/w03.json 9항목 검사, 3건 고침 — [4] 오타 "그길는"→"그 길은", [6] "여덟 줄"→"아홉 줄"(996–1004), [7] 발췌 87-129→87-137(Copy·Drop 양립 불가 문단 포함) | 검증: gen-pages·pages-test 통과 | 의문: 없음(교차 참조 min_non_zero_cap 153–166, RawVec drop 420–421, grow_impl_runtime 236, realloc 259, String 353–355/447/2363, append_elements 2930/2932, reserve 1471, marker 471–481 모두 맞음)
- analysis/w04.json 18항목 검사, 7건 고침 — [0] symbols 에서 발췌(1500–1532) 밖 Copy·Deref·PartialEq 제거(빈 목록), [1] 발췌 1558-1579→1558-1629(1626–1629행, 링크 없는 교차 참조), [11] &value[..1] 이 거짓인 조건 "둘째"→"셋째"(start=0 은 경계, end=1 이 경계 아님)+symbols 에서 발췌 밖 slice_error_fail 제거, [12] assert!(!s.is_char_boundary(2)) 의 줄 363→364(363행은 주석), [13] "첫 공백은 3번째 바이트"→"첫 공백의 바이트 위치는 3"(0부터 세는 바이트 인덱스), [14] 발췌 82-128→63-128(index 가 부르는 slice_error_fail 68행 포함, 심볼과 맞게) | 검증: gen-pages·pages-test 통과 | 의문: [14] 패닉 위치 s4_slices.rs:22:30 과 [0][5] 의 게스트 관찰(32비트에서 &[String] 8바이트)은 실행 관찰이라 코드로 확인 못 함(22:30 은 rustc 가 인덱스 식의 시작 열을 쓰는 것과 일치), [7][8][11] 의 발췌 밖 교차 참조(enumerate 18–21, index.rs 1–6, traits 237–243)는 링크가 걸려 있어 그대로 둠
- analysis/w05.json 9항목 검사, 3건 고침 — [2] "2.3의 마지막 줄"→"2.3의"(unwrap_or 는 s3_get_del.rs 72행, 74–76행이 더 있음), [3] symbols 에서 발췌(2448–2450) 밖 Debug 제거, [5] symbols 에서 발췌(1003–1005) 밖 len 제거 | 검증: gen-pages·pages-test 통과 | 의문: 없음(교차 참조 fmt/mod.rs 1053·2372·2965, vec/mod.rs 3053, option.rs 2247–2248, s4_command.rs 의 entry.key == key(String == &str) 모두 맞음)
- analysis/w06.json 9항목 검사, 7건 고침 — [0] 발췌 181-190→182-190(앞의 ToOwned 항목 179–181행의 마지막 줄에서 시작하던 것을 Box 항목의 특성 줄부터로), [1] "타입 인자는 셋"→"넷"(250행 A: Allocator = Global 이 발췌 안에 있음; 249행 S 와 250행 A 를 함께 적음, 제목도 같이), [5] <code>strlen 이름</code>→<code>strlen</code> 이름(한국어 단어까지 코드로 감쌈), [7] 발췌 2077-2090→2077-2091(collect 의 닫는 중괄호), [7] 같은 반복자(&str)의 collect::<String>() 가 받는 구현을 2409행 FromIterator<String> for String→2399행 FromIterator<&str> for String, [8] "테스트 여섯 개는 모두 assert_eq!(store.get(…), …) 꼴"→"같은 비교가 열두 번 나온다"(store.rs 4개·command.rs 2개, assert_eq! 12회, store.rs:69 에 assert! 도 있음), [8] 패닉 메시지 "assert_eq left: … right: …"→"assertion `left == right` failed … left: … right: …"(panicking.rs 435–442행) | 검증: gen-pages·pages-test 통과 | 의문: [8] 44행에서 빌리하는 이유 주장은 소스 주석에 없어 코드로 확인 못 함(두 값을 이동시키지 않으려는 통상적 설명과 어긋나지 않아 그대로 둠), [3] "같은 프로그램을 다시 돌려도 다를 수 있다"는 무작위 시드(18행)에 근거한 실행 관찰
- analysis/w07.json 11항목 검사, 15건 고침 — [1] symbols 에서 발췌 밖 unwrap 제거, [2] Expr::branch()→Try::branch(Expr)·symbols 에서 발췌 밖 Try 제거, [5] 발췌 687-700→687-706(호출·함수 끝)·symbols default_hook→__rust_end_short_backtrace·rust_begin_unwind/begin_panic_handler→panic_fmt(panic_impl)/622행 panic_handler·default_hook 메시지 형식에 ({tid}) 반영·"같은 파일" 제거(backtrace.rs 는 다른 파일), [6] None 113행→112행·&io::Error→&(dyn Error + 'static) 근거를 impl Error for &T(1100행)→io::Error 의 Error 구현(std/std/src/io/error.rs 738행), [7] symbols 에서 발췌 밖 Into 제거·"이 구현으로"→"그 From 구현으로", [8] 발췌 74-107→72-129(Debug derive·IntErrorKind 끝까지), [9] symbols 에서 발췌 밖 create 제거, [10] symbols 에서 발췌 밖 lines 제거 | 검증: gen-pages·pages-test 통과 | 의문: [4] RUST_BACKTRACE=1 프레임 0개·RUST_BACKTRACE=full 프레임 23개 및 [5] prefer-dynamic=no 동작은 게스트 실행 관찰이라 코드로 확인 못 함; intro 의 fs::write 는 store.rs 테스트(101행)에만 등장(본문 save 는 File::create)
- class-notes/w01.html 코드 인용 대조, 0건 고침 — move_error.rs:8:22·E0382·.clone()·hello.rs·Cargo.toml edition = "2024"·guess/src/main.rs(rand 대체 시각) 모두 소스와 맞음 | 검증: 변경 없음(gen-pages·pages-test 통과 상태) | 의문: 없음
- class-notes/w02.html 코드 인용 대조, 0건 고침 — s1_banner·s2_add·s3_functions·s4_repl·errors/e0384_mut.rs·e0308_semicolon.rs·checked_add/wrapping_add/saturating_add·패키지 구조 모두 소스와 맞음 | 검증: 변경 없음(gen-pages·pages-test 통과 상태) | 의문: 없음
- class-notes/w03.html 코드 인용 대조, 1건 고침 — Vec::push(line)→history.push(line)(Vec::push 는 &mut self 인자가 필요해 1인자 호출 불가, s3_history.rs:9·e0382_push.rs:6 은 history.push(line)) | 나머지(size_of::<String>() 12/24바이트·drop(c)·total_len·s1~s4)는 소스와 맞음 | 검증: gen-pages·pages-test 통과 | 의문: 없음
- class-notes/w04.html 코드 인용 대조, 1건 고침 — 14행 <strong> 안의 미변환 백틱 `&amp;mut T`·`&amp;T`→<code>&amp;mut T</code>·<code>&amp;T</code> | 나머지(s2_borrow_mut.rs 12–14행 println!/record·E0502·Vec::push·&str/&[T]·&line[a..b]·split_whitespace/split_once/find)는 소스와 맞음 | 검증: gen-pages·pages-test 통과 | 의문: 없음
- class-notes/w05.html 코드 인용 대조, 0건 고침 — Entry·Store·Store::new()·len/get(&self)·set/remove(&mut self)·Option<&str>·match/if let/let else/unwrap_or/unwrap·w02 s4_repl.rs:34(if name == "help")·Command·E0004 모두 소스와 맞음 | 검증: 변경 없음(gen-pages·pages-test 통과 상태) | 의문: 없음
- class-notes/w06.html 코드 인용 대조, 0건 고침 — w06 패키지 구조(minikv)·lib.rs(pub mod store;·pub use store::Store;)·Store.entries(HashMap<String, String>)·String(Vec<u8>)·s[0]·chars()/bytes()·#[cfg(test)] mod tests 모두 소스와 맞음 | 검증: 변경 없음(gen-pages·pages-test 통과 상태) | 의문: 없음
- class-notes/w07.html 코드 인용 대조, 0건 고침 — panic_points.rs(unwrap/인덱싱/expect)·store.rs:46(File::create(path)?)·store.rs:56–66(load 일괄 반영)·command.rs:30(words.next().ok_or(KvError::Empty)?)·main.rs:38(KvError::Empty 무시)·error.rs impl 3개(Display/Error/From<io::Error>) 모두 소스와 맞음 | 검증: gen-pages·pages-test 통과 | 의문: 없음 | rust-lab 완료
- analysis/w07.json intro (직접) "fs::read_to_string·fs::write"→"fs::read_to_string·File::create"(읽는 항목 [9] 의 제목과 예제 save 와 맞춤; fs::write 는 테스트에만 있다) | 검증: 아래 참조
