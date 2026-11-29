# Rust Lab

브라우저에서 바로 Rust를 컴파일하고 실행하는 실습 환경입니다. 설치할 것이 없습니다.
페이지를 열면 브라우저 안에서 x86 에뮬레이터([v86](https://github.com/copy/v86))가
작은 Linux를 부팅하고, 그 안에서 `rustc`와 `cargo`가 실제로 돕니다.
[python-lab](https://github.com/HimmelsscheibeVonNebra/python-lab)과 같은 구조이며,
「Rust 16주 수업 계획」의 Session 2(실습)에 맞춰 주차별 페이지를 둡니다.

버전 0.2.0 (2026-11-29) · 브라우저: rustc / cargo 1.97.1, 1~7주차 예제 28개 · PC: Docker 환경 (외부 크레이트, 9~15주차)

| 버전 | 내용 |
|---|---|
| 0.2.0 | 내 PC용 Docker 환경(`compose.yaml`, `docker/`), `pc/` 실습 코드, 설치 페이지(`setup.html`) |
| 0.1.0 | 브라우저 실습 환경, 1~7주차 |

## 두 가지 실습 환경

| | 브라우저 (이 사이트) | 내 PC의 Docker |
|---|---|---|
| 설치 | 없음 | Docker, Git |
| 속도 | 느림 (에뮬레이터) | PC 그대로 |
| 외부 크레이트 | 불가 (네트워크 없음) | 가능 |
| 내용 | 1~7주차 (`course/`) | 1~7주차 (`course/`) + 외부 크레이트·9~15주차 (`pc/`) |

## Docker로 실습하기

학생용 안내는 사이트의 **설치** 페이지(`setup.html`)에 운영체제별로 있습니다. 요약:

```sh
git clone https://github.com/HimmelsscheibeVonNebra/rust-lab.git && cd rust-lab
export LAB_UID=$(id -u) LAB_GID=$(id -g)   # Linux만: 만든 파일을 내 소유로
docker compose up -d --build              # 처음 한 번 이미지 빌드 (1~2GB, 몇 분)
docker compose exec lab bash              # 컨테이너 셸. 터미널을 하나 더 열어 또 실행하면 두 번째 셸
docker compose down                       # 종료
```

- 이미지: 공식 `rust:1-bookworm` + rustfmt, clippy, nano, python3, netcat. 실습에 쓰는 크레이트(rand, clap, serde, thiserror, tokio, cc)를 이미지에 미리 받아 두어 수업 중에는 네트워크 없이 빌드됩니다.
- 한 학기 동안 버전을 고정하려면 `RUST_TAG=1.100-bookworm docker compose build`처럼 태그를 지정합니다 (Docker Hub의 `rust` 이미지에 있는 태그인지 먼저 확인).
- `course/` → `/work/course`, `pc/` → `/work/pc`로 연결됩니다. 빌드 결과물은 볼륨 `/target`에 둡니다.
- `pc/`의 내용과 주차별로 볼 파일은 `pc/README.md`에 있습니다.
- 이 Docker 구성은 작성 환경에서 이미지 저장소에 접근할 수 없어 **빌드해 보지 못했습니다.** `pc/`의 코드 자체는 Rust 1.97에서 빌드·테스트·서버 실행까지 확인했습니다. 처음 한 번 `docker compose up -d --build`가 끝까지 되는지 확인해 주세요.

## 브라우저 실습 실행

정적 사이트입니다. 저장소 루트를 웹 서버로 열면 됩니다.

```sh
python3 -m http.server 8000        # http://localhost:8000
```

GitHub Pages에 올리면 그대로 동작합니다 (Settings → Pages → Deploy from a branch → main / root).
`file://`로 직접 열면 브라우저가 이미지 파일을 읽지 못하므로 반드시 웹 서버를 거칩니다.

## 구성

| 경로 | 내용 |
|---|---|
| `index.html`, `playground.html`, `setup.html`, `w01/` … `w07/` | 생성된 페이지 (`scripts/gen-pages.mjs`) |
| `chapters.json` | 목차: 주차 → 수업(class) |
| `examples-meta/<class>.json` | 예제: 소스, 실행 순서(▶ 버튼의 명령), 설명, 테스트 기대값 |
| `class-notes/md/<class>.md` → `class-notes/<class>.html` | 강의 내용 (`scripts/md-notes.py`) |
| `course/` | 1~7주차 실습 코드. 가상 머신의 `/home/student`, Docker의 `/work/course` |
| `pc/` | 외부 크레이트가 필요한 실습과 minikv 완성 참고본. Docker의 `/work/pc` |
| `compose.yaml`, `docker/Dockerfile`, `.dockerignore` | 내 PC용 Docker 환경 |
| `rootfs/overlay/` | 가상 머신의 시스템 파일 (init, inittab, 프로필, cargo 설정) |
| `images/bzImage` | Linux 6.12 i686 커널 (python-lab과 같은 것) |
| `images/base.cpio.gz` | Alpine 기반 최소 시스템: musl, BusyBox, nano |
| `images/rootfs.cpio.gz` | 부팅 이미지 = base + overlay + course (`scripts/repack-initramfs.py`) |
| `images/9p/` | Rust 툴체인. 파일별 zstd 조각으로, 처음 쓸 때 내려받습니다 |
| `build/`, `bios/`, `vendor/xterm/` | v86, SeaBIOS, xterm.js |
| `tests/` | Node.js에서 같은 가상 머신을 부팅해 예제를 실행하는 테스트 |

## 가상 머신 안

- 사용자 `student`, 홈 `/home/student` (예제 코드), 편집기 `nano`·`vi`
- `rustc`, `cargo`, `rustdoc` 1.97.1 (i686-unknown-linux-gnu), 링커로 `gcc` 15
- 네트워크 없음. crates.io 크레이트는 쓸 수 없습니다 → 표준 라이브러리만 쓰는 예제
- `/mnt/host`: 페이지의 **파일 올리기 / 받기**와 연결된 디렉터리
- 새로고침·재부팅하면 처음 상태로 돌아갑니다

### 왜 Ubuntu의 32비트 툴체인인가

v86은 32비트 x86만 에뮬레이션합니다. 32비트(i386)용 최신 rustc를 배포판 패키지로
제공하는 곳이 Ubuntu이므로, Ubuntu 26.10(stonking)의 i386 패키지를 내려받아
풀어 쓰고(설치하지 않습니다), 기본 시스템은 python-lab의 Alpine 그대로 둡니다.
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
| `cargo test` (6주차 minikv, 처음) | 약 75초 |

PC보다 수십 배 느립니다. 수업에서는 고치는 동안 `cargo check`를 쓰고, 긴 빌드가 필요한
단계는 페이지에 표시해 두었습니다. 빠르게 하려고 `~/.cargo/config.toml`에서 증분 컴파일을
끄고, 디버그 정보를 빼고, 표준 라이브러리를 동적 링크합니다(`-C prefer-dynamic`).
9p는 `cache=loose`로 마운트해 한 번 읽은 컴파일러를 메모리에 둡니다(가상 머신 메모리 512MB).

처음 컴파일할 때 브라우저가 툴체인 조각을 내려받습니다(압축 상태로 약 80MB:
`libLLVM` 36MB, `librustc_driver` 25MB 등). 이후에는 브라우저 캐시를 씁니다.

### 여기서 할 수 없는 것

- 외부 크레이트가 필요한 실습: `rand`(1주차는 대체 코드), `clap`(11주차), `serde`,
  `thiserror`, `tokio`(14주차). Docker 환경에서 합니다 (위).
- `rustfmt`, `clippy`: 이번 빌드에는 넣지 못했습니다(패키지 내려받기 실패).
  `PACKAGES="rustc cargo libstd-rust-dev gcc libc6-dev rustfmt rust-clippy" scripts/build-images.sh`로 추가할 수 있습니다.

## GitHub에 올리기

```sh
gh auth login                                   # 처음 한 번
scripts/publish-github.sh                       # HimmelsscheibeVonNebra/rust-lab, 비공개
scripts/publish-github.sh 소유자/이름 public     # 공개 + GitHub Pages 켜기
```

## 내용 고치기

```sh
# 예제 코드(course/)나 시스템 파일(rootfs/overlay/)을 고친 뒤
scripts/repack-initramfs.py          # images/rootfs.cpio.gz 다시 만들기 (몇 초)

# 예제 설명(examples-meta/), 강의 내용(class-notes/md/), 목차(chapters.json)를 고친 뒤
scripts/md-notes.py && node scripts/gen-pages.mjs

# 확인
node tests/smoke-test.mjs            # 툴체인 자체
node tests/examples-test.mjs [w03]   # 예제의 모든 단계를 실제로 실행 (전체 약 20분)
```

새 주차를 추가하려면 `course/wNN/`, `examples-meta/wNN.json`, `class-notes/md/wNN.md`를
만들고 `chapters.json`에 한 항목을 더합니다. 예제의 `expect`에는 출력에 반드시 있어야 할
문자열을 적습니다(문자열 하나 또는 목록). 일부러 컴파일 오류를 내는 예제는 오류 코드(`E0382`)를 적습니다.
`"manual": true`인 단계는 키보드 입력을 기다리므로 테스트가 건너뜁니다.

영어 문구는 `examples-meta/en/<class>.json`과 `class-notes/en/<class>.html`에 둡니다.
아직 없어서, 언어를 EN으로 두면 화면 틀만 영어이고 예제 설명은 한국어로 나옵니다.

## 툴체인 다시 만들기

```sh
pip install zstandard
scripts/build-images.sh                    # Ubuntu 26.10(stonking)의 rustc
SUITE=resolute scripts/build-images.sh     # Ubuntu 26.04 LTS의 rustc 1.93
```

Debian/Ubuntu 계열에서 `apt-get`, `dpkg-deb`, `strip`이 있으면 됩니다. Docker와 root 권한은
필요 없습니다. 패키지는 `.build/` 아래 전용 디렉터리로 내려받아 풀고, 문서·LTO·sanitizer를
지우고 표준 라이브러리 rlib의 디버그 섹션을 떼어 낸 뒤 `images/9p/`를 만듭니다(약 7분).
`images/base.cpio.gz`는 `scripts/make-base.py`로 python-lab의 이미지에서 Python을 뺀 것입니다.

## 출처와 라이선스

- v86 (BSD-2-Clause, `build/LICENSE.v86`), SeaBIOS (LGPL-3.0), xterm.js (MIT)
- `scripts/v86/`: v86의 9p 도구 (`scripts/v86/LICENSE`)
- Linux 커널 (GPL-2.0), Alpine Linux 패키지, Ubuntu의 rustc·cargo·gcc·glibc 패키지: 각 패키지의 라이선스
- 숫자 맞히기 예제는 The Rust Programming Language 2장의 프로그램을 따랐습니다 (MIT / Apache-2.0)
