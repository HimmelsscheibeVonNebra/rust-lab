# pc/ — 자기 PC(Docker)에서 하는 실습

브라우저 실습 환경에는 네트워크가 없어 crates.io의 크레이트를 쓸 수 없습니다.
외부 크레이트가 필요한 실습과 9~15주차는 여기서 합니다. 설치와 실행은 사이트의
**설치(setup.html)** 페이지, 또는 저장소 README의 "Docker로 실습하기"를 보세요.

```sh
docker compose up -d --build      # 저장소 루트에서
docker compose exec lab bash      # 컨테이너 안: /work/pc 가 이 디렉터리
```

| 디렉터리 | 내용 | 주차 |
|---|---|---|
| `w01-guess/` | 숫자 맞히기, 교재(TRPL 2장)대로 `rand` 크레이트 사용 | 1 |
| `minikv/` | 학기 프로젝트의 완성 참고본 | 9~15 |
| `tools/client.py` | 서버 실습용 TCP 클라이언트 (basic / race / idle) | 13, 14 |

## minikv 참고본에서 주차별로 볼 곳

| 주차 | 주제 | 파일 |
|---|---|---|
| 9 | 제네릭, 트레이트 | `src/recent.rs` (`Recent<T>`), `src/store.rs` (`Storage`), `src/engine.rs` (`Engine<S>`), `src/command.rs` (`FromStr`, `Display`) |
| 10 | 라이프타임, 테스트 | `src/command.rs` (`Request<'a>`), 각 파일의 `mod tests`, `tests/engine.rs`, `src/lib.rs`의 문서 테스트 |
| 11 | 클로저, 반복자, CLI | `src/store.rs` (`scan_where`, `LogReader`), `src/main.rs` (`clap`) |
| 12 | 스마트 포인터, 트레이트 객체 | `src/filter.rs` (`Box`), `src/store.rs` (`Drop`), `src/main.rs` (`Box<dyn Storage>`), `src/bin/tour_w09_w12.rs` |
| 13 | 스레드, 채널, 공유 상태 | `src/pool.rs`, `src/bin/server_threads.rs`, `src/bin/server_threads_onewrite.rs` |
| 14 | 비동기 | `src/bin/server_async.rs` (`tokio`) |
| 15 | unsafe, FFI, 매크로 | `src/ffi.rs`, `csrc/checksum.c`, `build.rs`, `src/lib.rs`의 `kv!` |

## 실행 예

```sh
cd /work/pc/minikv
cargo test                                   # 단위 17 + 통합 5 + 문서 2
cargo run -- set name Alice                  # 한 번 실행하는 모드
cargo run -- --engine file --file /tmp/kv.log    # 대화형, 파일 엔진
cargo run --bin tour_w09_w12

# 서버 실습: 셸 두 개 (docker compose exec lab bash 를 한 번 더)
cargo run --bin server_threads               # 셸 1: 127.0.0.1:7878
python3 ../tools/client.py 7878 basic        # 셸 2
python3 ../tools/client.py 7878 race
cargo run --bin server_async                 # 셸 1: 127.0.0.1:7879
python3 ../tools/client.py 7879 idle 200     # 셸 2
```

이 참고본은 수업 계획을 검증할 때 만든 완성 상태입니다. 주차별로 나눈 시작 코드와
단계별 예제(브라우저 실습의 1~7주차와 같은 형식)는 아직 없습니다.
