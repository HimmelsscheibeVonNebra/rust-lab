# Rust Lab

브라우저에서 바로 Rust를 컴파일·실행하고, 그 밑에서 **Rust 표준 라이브러리 소스**를 읽는 강의 사이트입니다.
설치할 것은 없습니다. 주차별 페이지를 열면 브라우저 안에서 x86 에뮬레이터([v86](https://github.com/copy/v86))가
Linux를 부팅하고, 그 안의 `rustc`·`cargo`가 예제를 실제로 컴파일해 실행합니다(▶ 단계가 터미널에 입력됨).
그 아래에서 그 예제가 쓰는 `core`·`alloc`·`std`의 실제 소스(줄 번호 그대로)를 읽습니다.
[python-lab](https://github.com/HimmelsscheibeVonNebra/python-lab)과 같은 구조의 공용 툴킷(lab-kit)으로 만들었으며,
「Rust 16주 수업 계획」의 Session 2(실습)에 맞춰 1~7주차 페이지를 둡니다.

버전 0.3.0 (2026-12-05) · 브라우저: rustc / cargo 1.97.1, 1~7주차 예제 28개, 소스 분석 80항목 · PC: Docker 환경 (외부 크레이트, 9~15주차)

| 버전 | 내용 |
|---|---|
| 0.3.0 | lab-kit 위에 재구성: 소스 분석(`analysis/`), 원본 소스(`src/`)와 교차 참조 소스 뷰어, 7주차 예제의 백트레이스 단계 수정 |
| 0.2.0 | 내 PC용 Docker 환경(`compose.yaml`, `docker/`), `pc/` 실습 코드, 설치 페이지(`setup.html`) |
| 0.1.0 | 브라우저 실습 환경, 1~7주차 |

## 두 가지 실습 환경

| | 브라우저 (이 사이트) | 내 PC의 Docker |
|---|---|---|
| 설치 | 없음 | Docker, Git |
| 속도 | 느림 (에뮬레이터) | PC 그대로 |
| 외부 크레이트 | 불가 (네트워크 없음) | 가능 |
| 내용 | 1~7주차 (`course/`) | 1~7주차 (`course/`) + 외부 크레이트·9~15주차 (`pc/`) |

Docker 환경은 `compose.yaml`·`docker/Dockerfile` 그대로이고, 설치 안내는 `setup.html`에 있습니다.

## 로컬에서 열기

정적 사이트입니다. 저장소 루트를 웹 서버로 열면 됩니다.

```sh
python3 scripts/serve.py 8000        # http://127.0.0.1:8000/
```

`scripts/serve.py`는 HTTP Range 요청과 `Cache-Control: no-store`를 지원하는 작은 서버입니다(`python3 -m http.server`로도 열립니다).
`file://`로 직접 열면 브라우저가 WASM과 이미지를 읽지 못하므로 반드시 웹 서버를 거칩니다.
GitHub Pages에 올리면 그대로 동작합니다 (Settings → Pages → Deploy from a branch → main / root).

**에뮬레이터는 탭이 화면에 그려지는 동안만 돌아갑니다.** 탭을 가리거나 창을 최소화하면 멈췄다가 돌아옵니다.

## 주차별 페이지의 구성

각 주차(`w01/` … `w07/`)의 `index.html`은 `scripts/gen-pages.mjs`가 만듭니다. 위에서부터:

1. **가상 머신**: xterm.js 터미널과 ▶ 단계들. 단계를 누르면 그 명령이 터미널에 입력됩니다.
2. **강의 내용**: `class-notes/md/<주차>.md` (`class-notes/<주차>.html`)
3. **소스 분석**: 예제가 쓰는 표준 라이브러리의 원본 발췌(접었다 펼 수 있음, 실제 줄 번호)와 설명.
   `analysis/<주차>.json`의 각 항목은 파일·줄 범위·심볼을 가리키고, 생성기가 **모두 실제 파일과 대조**합니다.
4. **소스 뷰어**: `src/`의 파일 전체와 심볼 검색·정의로 건너뛰기 (`src-index.json`, `js/codeview.js`).

`playground.html`은 예제 없이 가상 머신만 있는 페이지이고, `index.html`은 전체 목차입니다.

## 저장소 구성

| 경로 | 내용 |
|---|---|
| `site.json` | 사이트 설정: 페이지 목록, 가상 머신 구성(메모리 512MB, 커널·initramfs, 9p, 프롬프트), 테마 |
| `index.html`, `playground.html`, `w01/` … `w07/` | 생성된 페이지 (`scripts/gen-pages.mjs`) — 직접 고치지 않습니다 |
| `setup.html` | 내 PC용 Docker 환경 설치 안내 |
| `chapters.json` | 목차: 주차 → 수업(class) |
| `examples-meta/<class>.json` | 예제: 소스, 실행 순서(▶ 버튼의 명령), 설명, 테스트 기대값(`expect`) |
| `class-notes/md/<class>.md` → `class-notes/<class>.html` | 강의 내용 (`scripts/md-notes.py`) |
| `analysis/w01.json` … `w07.json` | 소스 분석 항목: 파일, 줄 범위, 심볼, 설명 |
| `src/` | 분석 대상 원본 소스 113개: Rust 1.97.1 표준 라이브러리 82개(`std/core`, `std/alloc`, `std/std`) + 수업 코드 28개(`minikv/`) + 라이선스 3개. **바이트 그대로** 복사한 것이므로 줄 번호가 원본과 같습니다 |
| `src.manifest.json` | `src/`에 들어갈 파일 목록 (영역별) |
| `src-index.json` | 심볼·정의·사용 위치 인덱스 (`scripts/gen-src-index.py`, 112개 파일·2,049심볼·697KB) |
| `course/` | 1~7주차 실습 코드. 가상 머신의 `/home/student`, Docker의 `/work/course` |
| `pc/` | 외부 크레이트가 필요한 실습과 minikv 완성 참고본. Docker의 `/work/pc` |
| `compose.yaml`, `docker/Dockerfile`, `.dockerignore` | 내 PC용 Docker 환경 |
| `rootfs/overlay/` | 가상 머신의 시스템 파일 (init, inittab, 프로필, cargo 설정) |
| `images/bzImage` | Linux 6.12 i686 커널 (python-lab과 같은 것) |
| `images/base.cpio.gz` | Alpine 기반 최소 시스템: musl, BusyBox, nano |
| `images/rootfs.cpio.gz` | 부팅 이미지 = base + overlay + course (`scripts/repack-initramfs.py`) |
| `images/9p/` | Rust 툴체인. 파일별 zstd 조각(2,256개)으로, 처음 쓸 때 내려받습니다 |
| `build/`, `bios/`, `vendor/xterm/` | v86, SeaBIOS·VGA BIOS, xterm.js |
| `css/`, `js/` | 페이지 스타일, 가상 머신·소스 뷰어 스크립트 |
| `scripts/` | 생성기·인덱스·이미지 빌드·서버 (lab-kit에서 복사한 것과 이 사이트 고유의 것) |
| `tests/` | Node.js에서 같은 가상 머신을 부팅해 실행하는 테스트 |
| `docs/` | 작업 기록(`WORKLOG.md`), 툴킷 결함 기록(`kit-issues.md`), 스크린샷, 수업 계획서 |

## 가상 머신 안

게스트가 실제로 보고한 값입니다(`tests/boot.json`, `tests/boot-test.mjs`가 매번 확인).

| 항목 | 값 |
|---|---|
| `rustc -V` | `rustc 1.97.1 (8bab26f4f 2026-07-14) (built from a source tarball)` |
| 커밋 해시 | `8bab26f4f68e0e26f0bb7960be334d5b520ea452` = 분석 대상 `rust-src 1.97.1`의 해시 |
| 호스트·LLVM | `i686-unknown-linux-gnu` · LLVM 22.1.6 |
| `cargo -V` | `cargo 1.97.1 (c980f4866 2026-06-30) (built from a source tarball)` |
| `gcc --version` | `gcc (Ubuntu 15.3.0-4ubuntu1) 15.3.0` (`i686-linux-gnu`), GNU ld 2.47 |
| 커널 | `Linux rust-lab 6.12.40-kernellab … i686 Linux` |
| sysroot | `/mnt/9p/u/usr/lib/rust-1.97` |
| 사용자·홈 | `student`, `/home/student` (예제 코드), 편집기 `nano`·`vi` |
| 네트워크 | 없음. crates.io 크레이트는 쓸 수 없습니다 → 표준 라이브러리만 쓰는 예제 |
| `/mnt/host` | 페이지의 **파일 올리기 / 받기**와 연결된 디렉터리 |

새로고침·재부팅하면 처음 상태로 돌아갑니다.

### 왜 Ubuntu의 32비트 툴체인인가

v86은 32비트 x86만 에뮬레이션합니다. 32비트(i386)용 최신 rustc를 배포판 패키지로
제공하는 곳은 Ubuntu이므로, Ubuntu 26.10(stonking)의 i386 패키지(`rustc`, `cargo`, `libstd-rust-dev`, `gcc`, `libc6-dev`)를
내려받아 풀어 쓰고(설치하지 않습니다), 기본 시스템은 python-lab의 Alpine 그대로 둡니다.
glibc 프로그램은 `/lib/ld-linux.so.2`와 `/usr/lib/i386-linux-gnu`의 심볼릭 링크를 통해
9p 위의 툴체인을 찾습니다.

### 속도 (Node.js의 v86에서 측정, 브라우저도 비슷한 수준)

| 작업 | 시간 |
|---|---|
| 부팅 | 6~10초 |
| `rustc --version` (첫 실행: 툴체인 내려받기 포함, 로컬 기준) | 5~8초 |
| `rustc hello.rs` | 약 11초 |
| `cargo check` (작은 패키지) | 3~8초 |
| `cargo run` (파일 하나짜리 바이너리) | 9~16초 |
| `cargo build` (6주차 minikv: 라이브러리 + 바이너리 2개, 처음) | 약 60초 |
| 7주차 2.1의 마지막 단계 (std를 정적으로 링크, 다시 빌드) | 약 2분 |

PC보다 수십 배 느립니다. 수업에서는 고치는 동안 `cargo check`를 쓰고, 긴 빌드가 필요한 단계는 ▶ 단계의 설명에 적어 두었습니다.
빠르게 하려고 `~/.cargo/config.toml`에서 증분 컴파일을 끄고, 디버그 정보를 빼고, 표준 라이브러리를 동적 링크합니다(`-C prefer-dynamic`).
9p는 `cache=loose`로 마운트해 한 번 읽은 컴파일러를 메모리에 둡니다(가상 머신 메모리 512MB).

처음 컴파일할 때 브라우저가 툴체인 조각을 내려받습니다(`images/9p/` 162MB 중 쓰는 것만: 가장 큰 조각은 `libLLVM` 37MB, `librustc_driver` 27MB).
이후에는 브라우저 캐시를 씁니다.

### 알려진 특성: 7주차 2.1의 짧은 백트레이스

이 이미지는 `std`를 동적 라이브러리로 링크하고, 배포판 패키지의 `libstd-*.so`에는 심볼 표가 없습니다.
그래서 `RUST_BACKTRACE=1`의 **짧은** 백트레이스는 `stack backtrace:` 줄만 찍고 프레임이 비어 있습니다
(필터의 시작 표시 `__rust_end_short_backtrace` 프레임의 이름을 읽을 수 없기 때문 — `std/std/src/sys/backtrace.rs` 88–104행).
`RUST_BACKTRACE=full`로는 프레임이 모두 찍히고, `RUSTFLAGS="-C prefer-dynamic=no"`로 std를 정적으로 링크하면 짧은 백트레이스도 제대로 나옵니다.
예제 2.1은 이 세 단계를 차례로 보여 주고, 7주차 소스 분석 5·6번이 그 까닭을 소스로 설명합니다.

### 여기서 할 수 없는 것

- 외부 크레이트가 필요한 실습: `rand`(1주차는 대체 코드), `clap`(11주차), `serde`,
  `thiserror`, `tokio`(14주차). Docker 환경에서 합니다 (위).
- `rustfmt`, `clippy`: 이번 빌드에는 넣지 못했습니다(패키지 내려받기 실패).
  `PACKAGES="rustc cargo libstd-rust-dev gcc libc6-dev rustfmt rust-clippy" scripts/build-images.sh`로 추가할 수 있습니다.

## 내용 고치기

```sh
# 예제 설명(▶ 단계의 명령·설명·기대값)을 고친 뒤
$EDITOR examples-meta/w03.json && node scripts/gen-pages.mjs

# 강의 내용을 고친 뒤 (Markdown → HTML)
$EDITOR class-notes/md/w03.md && scripts/md-notes.py && node scripts/gen-pages.mjs

# 소스 분석을 고치거나 더한 뒤 — 파일·줄 범위·심볼이 실제 소스와 다르면 생성이 멈춥니다
$EDITOR analysis/w03.json && node scripts/gen-pages.mjs

# 확인
node tests/pages-test.mjs            # 페이지: 링크·예제 id·심볼·발췌 (수 초)
node tests/examples-test.mjs w03     # 예제의 모든 단계를 가상 머신에서 실제로 실행 (한 주차에 수 분)
```

소스 분석 항목 하나는 `title`·`text`(HTML 조각: `p`, `code`, `a`, `ul`, `li` … 만 쓸 수 있음)·`file`(`src/` 기준 경로)·
`lines`(`"N"` 또는 `"N-M"`)·`symbols`(`src-index.json`에 있는 심볼 이름)로 이루어집니다.
`src/`에 없는 파일을 인용하려면 `src.manifest.json`에 경로를 더하고 `scripts/curate-src.py`로 다시 복사한 뒤
`scripts/gen-src-index.py`를 다시 돌립니다. `src/`의 파일은 직접 고치지 않습니다 — 줄 번호가 원본과 달라집니다.

예제의 `expect`에는 출력에 반드시 있어야 할 문자열을 적습니다(문자열 하나 또는 목록). 일부러 컴파일 오류를 내는 예제는
오류 코드(`E0382`)를 적습니다. `"manual": true`인 단계는 키보드 입력을 기다리므로 테스트가 건너뜁니다.
새 주차를 추가하려면 `course/wNN/`, `examples-meta/wNN.json`, `class-notes/md/wNN.md`, `analysis/wNN.json`을 만들고
`chapters.json`에 한 항목을 더합니다. 영어 오버레이(`examples-meta/en/`)는 아직 없어서 언어 전환 단추가 없습니다.

툴킷의 복사본을 최신으로 맞추려면 `sh <lab-kit>/kit-sync.sh <이 저장소>` (툴킷 → 사이트 방향으로만 복사).
이 사이트의 `scripts/gen-src-index.py`는 툴킷 결함 1에 대한 패치가 들어 있습니다(`docs/kit-issues.md`).

## 이미지·소스 다시 만들기

```sh
scripts/repack-initramfs.py          # images/rootfs.cpio.gz 다시 만들기 (course/·rootfs/overlay/를 고친 뒤, 몇 초)
scripts/build-images.sh              # images/9p/ 툴체인 다시 만들기 (Ubuntu 26.10 stonking, 약 7분)
SUITE=resolute scripts/build-images.sh     # Ubuntu 26.04 LTS의 rustc 1.93
scripts/make-base.py                 # images/base.cpio.gz (python-lab의 이미지에서 Python을 뺀 것)

# 분석 대상 소스: rust-src 1.97.1을 받아 풀어 놓은 디렉터리에서
python3 -I scripts/curate-src.py <rust-src-1.97.1을 푼 곳> --check   # src/ 113개가 원본과 바이트 단위로 같은지 확인
python3 -I scripts/curate-src.py <rust-src-1.97.1을 푼 곳>           # 목록(src.manifest.json)대로 다시 복사
python3 scripts/gen-src-index.py                                          # src-index.json 다시 만들기
```

`build-images.sh`는 Debian/Ubuntu 계열에서 `apt-get`, `dpkg-deb`, `strip`이 있으면 됩니다. Docker와 root 권한은
필요 없습니다. 패키지는 `.build/` 아래 전용 디렉터리로 내려받아 풀고, 문서·LTO·sanitizer를
지우고 표준 라이브러리 rlib의 디버그 섹션을 떼어 낸 뒤 `images/9p/`를 만듭니다.
툴체인 버전을 바꾸면 분석 대상 `rust-src`의 버전도 같게 맞춰야 합니다(게스트의 `rustc --version --verbose` 커밋 해시와
`rust-src`의 `git-commit-hash`가 같아야 줄 번호가 뜻대로입니다).

### 이미지 크기

| 파일 | 크기 |
|---|---|
| `images/bzImage` | 4,063,744 B (3.9 MB) — 부팅마다 내려받음 |
| `images/rootfs.cpio.gz` | 5,070,989 B (4.8 MB) — 부팅마다 내려받음 |
| `images/base.cpio.gz` | 5,054,007 B (4.8 MB) — 다시 만들기용, 페이지는 쓰지 않음 |
| `images/9p/` | 162 MB (조각 2,256개) — 쓸 때만 내려받음 |
| `build/` (v86.wasm 포함) | 2.7 MB |
| `bios/` | 168 KB |
| `src/` + `src-index.json` | 4.0 MB + 697 KB — 소스 뷰어가 파일별로 가져감 |

## 테스트

Node.js가 있으면 됩니다(브라우저 없이 같은 v86으로 부팅).

| 명령 | 하는 일 | 시간 |
|---|---|---|
| `node tests/pages-test.mjs` | 생성된 페이지의 링크·예제 id·심볼·발췌가 모두 해소되는지 | 수 초 |
| `node tests/boot-test.mjs [class=w03]` | 한 번 부팅하고 `tests/boot.json`의 명령(`rustc -V`, `cargo -V`, `gcc --version`, `uname -a`, …) 확인 | 약 1분 |
| `node tests/examples-test.mjs [w03 …]` | 예제의 모든 단계를 학생과 똑같이 입력해 실행. 기록은 `tests/out/<주차>.log` | 전체 약 19분 |
| `node tests/smoke-test.mjs` | 옛 테스트(툴체인 점검). 0.3.0에서는 다시 돌리지 않았음 | 약 1분 |

환경 변수 `STEP_TIMEOUT_MS`(기본 180초), `SLOW_TIMEOUT_MS`(600초, `"slow": true`인 예제), `BOOT_TIMEOUT_MS`(240초), `VERBOSE=1`(콘솔 출력).

## 검증 범위 (0.3.0, 2026-12-05)

**확인한 것**

- `node tests/examples-test.mjs` (전체): 28개 예제 28 통과, 실패 0 (01:05~01:24). 7주차 2.1의 단계를 고친 뒤 같은 테스트를 7주차만 다시 돌려 4/4 통과 (13:30~13:34).
  출력은 `tests/out/w0*.log`에 기록됨(예: `attempt to add with overflow`, `index out of bounds: the len is 2 but the index is 2`, 짧은 백트레이스의 빈 프레임, `=full`의 프레임 23개, 정적 링크의 6프레임).
- `node scripts/gen-pages.mjs`와 `node tests/pages-test.mjs`: 9개 페이지, 28개 예제, 소스 분석 80항목, 112개 소스 파일의 링크·id·심볼·발췌가 모두 해소됨.
- 게스트가 실제로 보고한 툴체인 값(`tests/boot.json`)과 `rust-src 1.97.1`의 커밋 해시가 일치함. `scripts/curate-src.py --check`: `src/` 113개가 원본과 바이트 단위로 같음.
- 로컬 서버 + 실제 브라우저(ZCode 내장 Chromium, 1280×900)에서 `w07/index.html`: 부팅 배너 `Rust Lab -- rustc 1.97.1`와 프롬프트 확인,
  ▶ 단계 `cargo run -q --bin panic_points unwrap`을 눌러 명령이 입력되고 `thread 'main' (76) panicked at src/bin/panic_points.rs:13:34:` / `called `Option::unwrap()` on a `None` value` 가 찍힌 뒤 프롬프트가 돌아오는지 확인,
  소스 분석 항목(원본 발췌 70–104행, 실제 줄 번호·심볼 링크)이 화면에 제대로 그려지는지 확인 (14:01~14:07, 스크린샷 `docs/screenshots/w07-*.png` 3장).

**확인하지 못했거나 약한 것**

- 브라우저 확인은 Chromium 한 종류, 로컬 서버, 7주차 페이지의 ▶ 단계 하나뿐입니다(그 첫 `cargo run`은 브라우저에서 약 1분 걸렸다). Firefox·Safari, 모바일, GitHub Pages 배치(`.nojekyll` 포함)는 이번 실행에서 확인하지 않았습니다.
- Docker 환경(`compose.yaml`, `pc/`, `setup.html`)은 0.2.0의 것이 그대로이며 lab-kit 재구성 뒤에는 돌려 보지 않았습니다.
- 짧은 백트레이스가 비어 보이는 문제(위 "알려진 특성")는 예제와 분석으로 **설명**만 했고 이미지는 고치지 않았습니다. 고치려면 기본 링크 방식을 바꿔야 하고 링크가 수 초 느려집니다.
- 표준 라이브러리 안의 `RandomState`·`next_code_point` 등 일부 이름은 `src/`에 없어 글에서만 언급됩니다(링크되지 않음).
- 영어 오버레이는 없습니다. `rustfmt`·`clippy`는 이미지에 없습니다.

## 출처와 라이선스

- **v86** — BSD-2-Clause. 본문: `build/LICENSE.v86` ("Copyright (c) 2012, The v86 contributors"). v86의 9p 도구: `scripts/v86/LICENSE`.
- **xterm.js** — MIT. 본문: `vendor/xterm/LICENSE` (The xterm.js authors, SourceLair, Christopher Jeffrey).
- **SeaBIOS**(및 VGA BIOS, `bios/`) — LGPL-3.0. 본문: `LICENSES/LGPL-3.0.txt`. 저장소에는 바이너리만 있고 소스는 없습니다.
- **Linux 커널** (`images/bzImage`, 6.12) — GPL-2.0. python-lab의 커널과 같은 것입니다. 본문: `LICENSES/GPL-2.0.txt`, `LICENSES/Linux-COPYING.txt`, `LICENSES/Linux-syscall-note.txt`(Linux 6.12.40 트리의 것).
- **Rust 표준 라이브러리** (`src/std/`, rust-src 1.97.1) — MIT OR Apache-2.0. 본문: `src/std/LICENSE-MIT`, `src/std/LICENSE-APACHE`, `src/std/COPYRIGHT`.
- **Ubuntu 26.10 i386 패키지** (`images/9p/`: rustc, cargo, libstd-rust-dev, gcc, libc6-dev 등) — rustc·cargo는 MIT OR Apache-2.0,
  GCC는 GPL-3.0 (런타임 라이브러리 libgcc·libstdc++는 GPL-3.0 with GCC Runtime Library Exception 3.1). 원문: `LICENSES/Rust-MIT.txt`·`LICENSES/Rust-APACHE-2.0.txt`, `LICENSES/GPL-3.0.txt`·`LICENSES/GCC-exception-3.1.txt` — 각 프로젝트의 표준 라이선스 원문이며 패키지에 든 저작권 파일과 대조하지는 않았습니다.
- **Alpine Linux 패키지** (`images/base.cpio.gz`): musl (MIT), BusyBox (GPL-2.0), nano (GPL-3.0) — 원문: `LICENSES/musl-MIT.txt`, `LICENSES/GPL-2.0.txt`, `LICENSES/GPL-3.0.txt`.
- 숫자 맞히기 예제는 The Rust Programming Language 2장의 프로그램을 따랐습니다 (MIT / Apache-2.0).
- 라이선스 원문 모음의 색인은 `LICENSES/README.md`다.

## GitHub에 올리기

```sh
gh auth login                                   # 처음 한 번
scripts/publish-github.sh                       # HimmelsscheibeVonNebra/rust-lab, 비공개
scripts/publish-github.sh 소유자/이름 public     # 공개 + GitHub Pages 켜기
```
