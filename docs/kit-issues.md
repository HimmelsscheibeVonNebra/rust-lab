# lab-kit 결함 기록 (rust-lab)

lab-kit는 읽기 전용이다. 키트의 결함 때문에 막히면 **사이트 안의 복사본**을 고쳐 진행하고,
그 차이를 이 파일에 적는다. 키트를 다시 동기화(`kit-sync.sh`)하면 아래 패치는 덮어써지므로, 그때는 다시 적용한다.

## 1. `scripts/gen-src-index.py` — 최신 Rust 소스의 트레이트를 심볼로 보지 못한다

- **상황**: rust-src 1.97.1 의 `core`는 트레이트 대부분을 `pub const trait …` 로 선언한다(`Iterator`, `Clone`, `Drop`,
  `FromStr`, `From`, `Into`, `Default`, `Deref`, `Index`, `Fn`/`FnMut`/`FnOnce`, `Ord`, `PartialEq` … `src/` 안에 28곳).
  `pub unsafe trait`(`GlobalAlloc`, `Searcher` … 12곳), `pub auto trait Unpin`, `pub macro Clone(…)`(derive용 4곳)도 있다.
- **증상**: 키트의 `RUST_TYPE` 정규식은 `pub` 바로 뒤에 `struct|enum|trait|union`이 오는 줄만 본다.
  1. 트레이트 이름이 `src-index.json`의 심볼에 없다 → `analysis/*.json`의 `symbols` 에 `Drop`, `Clone`, `FromStr` 을 쓰면
     `gen-pages`가 멈춘다(`symbol "Drop" is not in src-index.json`). 뷰어·발췌에서 그 트레이트 이름은 링크가 되지 않는다.
  2. 더 나쁜 쪽: `pub const trait Clone: Sized {` 가 `RUST_CONST`(`const 이름`)에 맞아 **`trait`라는 가짜 심볼**이
     인덱스에 들어간다(정의 32곳, 사용 위치는 상한인 400곳까지 기록). `pub const unsafe trait`(2곳: `SliceIndex`, `TrivialClone`)은
     **`unsafe`라는 가짜 심볼**이 된다. 그 결과 소스의 `trait`·`unsafe` 키워드가 심볼 링크로 칠해지고,
     `Iterator`처럼 흔한 트레이트 이름의 사용 위치 400곳 자리를 가짜 심볼이 차지한다.
- **고침**(사이트 복사본 `scripts/gen-src-index.py`): 키워드 앞의 `const`/`unsafe`/`auto` 수식어를 허용하고,
  `macro_rules!`과 더불어 `pub macro 이름(…)`/`macro 이름 {` 도 매크로 정의로 본다.
- **확인**(2026-12-05, 키트 원본과 패치본을 각각 돌려 비교): 심볼 `1892` → `1973`. 가짜 `trait`·`unsafe` 사라짐.
  새로 잡힌 것 83개: 트레이트 49개(`AsRef AsMut Clone Default Deref DerefMut Drop Eq Fn FnMut FnOnce Freeze From FromStr
  GlobalAlloc Index IndexMut Into IntoIterator Iterator Ord PartialEq PartialOrd RangeBounds Send SliceIndex Step Sync Try
  TryFrom TryInto Unpin` 포함)와 `macro` 꼴의 매크로 34개(`derive global_allocator cfg_select const_panic panic_2015 panic_2021` …).

```diff
--- lab-kit/assets/scripts/gen-src-index.py
+++ rust-lab/scripts/gen-src-index.py
@@ (모듈 docstring)
-  Rust   fn, struct, enum, trait, union, type, mod {…}, const, static, macro_rules!
+  Rust   fn, struct, enum, trait, union, type, mod {…}, const, static, macro_rules!, macro
+         (trait 앞의 const / unsafe / auto 수식어는 무시한다: "pub const trait Iterator")
@@
 PUB = r"(?:pub(?:\([^)]*\))?\s+)?"
 RUST_FN = re.compile(r"^\s*" + PUB + r"(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:extern\s+(?:\"[^\"]*\"\s+)?)?fn\s+([A-Za-z_]\w*)")
-RUST_TYPE = re.compile(r"^\s*" + PUB + r"(?:struct|enum|trait|union)\s+([A-Za-z_]\w*)")
+RUST_MODIFIERS = r"(?:(?:const|unsafe|auto)\s+)*"
+RUST_TYPE = re.compile(r"^\s*" + PUB + RUST_MODIFIERS + r"(?:struct|enum|trait|union)\s+([A-Za-z_]\w*)")
 RUST_ALIAS = re.compile(r"^\s*" + PUB + r"type\s+([A-Za-z_]\w*)")
 RUST_MOD = re.compile(r"^\s*" + PUB + r"mod\s+([A-Za-z_]\w*)\s*\{")
 RUST_CONST = re.compile(r"^\s*" + PUB + r"(?:static|const)\s+(?:mut\s+)?([A-Za-z_]\w*)")
-RUST_MACRO = re.compile(r"^\s*macro_rules!\s*([A-Za-z_]\w*)")
+RUST_MACRO = re.compile(r"^\s*" + PUB + r"(?:macro_rules!\s*|macro\s+)([A-Za-z_]\w*)")
```

(`RUST_TYPE` 이 `RUST_CONST` 보다 먼저 검사되므로 `pub const trait X` 는 더 이상 `const` 로 해석되지 않는다.)

- **영향**: 키트의 다른 사이트(C·MINIX·Linux 커널·Python)는 이 형식이 없어 영향이 없다. `fixture` 는 Python 소스라 재현되지 않는다.
- **제안**: 키트에 같은 패치를 넣고, `SITE-RECIPE.md` §2 의 심볼 이름 규칙에 "트레이트 앞의 `const`/`unsafe`/`auto`는 무시" 를 적는다.

## 키트 쪽 변화(2026-12-06)

- 1번(트레이트 수식어)은 키트에 반영되어 있다(`RUST_MODIFIERS`, `pub macro`). 이 사이트 복사본은 키트와 같다.
- `js/vm.js`·`js/lab.js`·`tests/guest.mjs`: 에뮬레이터를 만든 직후 `labVm.afterCreate(vm, emulator)` 를 부른다
  (`machine.modemLines`, MINIX 용. 이 사이트는 쓰지 않는다).
- `scripts/gen-src-index.py`: C 함수 정의 인식이 넓어졌다(한 줄짜리 정의·옛 스타일 정의·주석 제거, `lab-kit/README.md` §3.6).
  이 사이트 색인은 `minikv/reference/csrc/checksum.c` 의 `kv_checksum` 하나가 추가된 것 외에 그대로다(2049개).
