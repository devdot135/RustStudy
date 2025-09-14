## RustStudy (macOS) — 러스트 학습 프로젝트 가이드

이 레포는 러스트를 처음 시작하는 분을 위한 학습용 워크스페이스입니다. macOS(zsh) 기준으로 설치, 환경설정, 실행 방법, 자주 하는 실수와 해결책을 정리했습니다.

---

### 설치와 환경 설정 (처음 한 번만)
- **러스트 설치**: 공식 설치 스크립트 사용
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
- 설치가 끝나면 현재 쉘에 **일시적으로 PATH 적용**:
```bash
source "$HOME/.cargo/env"
```
- zsh에 **영구 적용**(새 터미널마다 자동 설정):
```bash
echo 'source "$HOME/.cargo/env"' >> "$HOME/.zshrc"
```
- 설치/경로 확인:
```bash
rustup --version
rustc --version
cargo --version
```

> 위 명령들이 정상 출력되면 설정 완료입니다. 출력이 없다면 “자주 하는 실수와 해결책”을 참고하세요.

---

### 프로젝트 구조
```
/Users/joseph/RustStudy
├─ Cargo.toml            # 워크스페이스 루트
├─ .gitignore
└─ apps/
   ├─ hello/             # 샘플 바이너리(실행 파일) 크레이트
   │  ├─ Cargo.toml
   │  └─ src/main.rs
lessons/                 # 50강 예제 파일(.rs) 모음
  ├─ lesson01_hello.rs
  ├─ lesson02_variables.rs
  ├─ lesson03_scalars.rs
  ├─ lesson04_compounds.rs
  ├─ lesson05_control_flow.rs
  ├─ lesson06_functions.rs
  ├─ lesson07_ownership1.rs
  ├─ lesson08_ownership2.rs
  ├─ lesson09_lifetimes.rs
  ├─ lesson10_strings.rs
  ├─ lesson11_structs.rs
  └─ lesson12_enums_match.rs
```

---

### 빌드와 실행
- 루트에서 전체 워크스페이스 빌드:
```bash
cd /Users/joseph/RustStudy
cargo build
```
- 샘플 앱 실행(루트에서):
```bash
cargo run --bin hello -- --name Joseph
```
  - `--` 뒤는 실행 프로그램(여기서는 `hello`)에 전달할 인자입니다.
- 크레이트 디렉터리에서 직접 실행도 가능:
```bash
cd /Users/joseph/RustStudy/apps/hello
cargo run -- --name Joseph
```

---

### 50강 커리큘럼과 레슨 실행(파일 기반)
- 커리큘럼 문서: `CURRICULUM.md` (주제/진도 및 실행 가이드)
- 개별 예제 파일 컴파일/실행(예: 1강):
```bash
rustc /Users/joseph/RustStudy/lessons/lesson01_hello.rs -o /Users/joseph/RustStudy/target/lesson01
/Users/joseph/RustStudy/target/lesson01
```
  - 다른 강의도 파일명을 바꿔 동일하게 실행하면 됩니다.

---

### 유용한 명령어
```bash
# 러스트 업데이트(컴파일러/도구 업데이트)
rustup update

# 포매터/린터(미설치 시 자동 설치 또는 아래 참고)
cargo fmt
cargo clippy

# 테스트
cargo test

# 의존성 추가(예: anyhow)
cd /Users/joseph/RustStudy/apps/hello
cargo add anyhow
```
- 만약 `cargo fmt` 또는 `cargo clippy`가 없다면 컴포넌트를 추가하세요:
```bash
rustup component add rustfmt
rustup component add clippy
```

---

### 자주 하는 실수와 해결책(FAQ)
- **문제: `zsh: command not found: rustc`**
  - **원인**: 새 터미널에서 러스트 PATH가 적용되지 않음.
  - **해결**:
    1) 현재 터미널에서 일시 적용: `source "$HOME/.cargo/env"`
    2) 영구 적용: `echo 'source "$HOME/.cargo/env"' >> "$HOME/.zshrc"` 후 터미널 재시작

- **문제: `cargo run` 인자 전달이 안 됨**
  - **원인**: `cargo run`의 인자와 프로그램 인자를 구분하지 않음.
  - **해결**: `cargo run -- <여기부터 프로그램 인자>` 형태 사용. 예) `cargo run --bin hello -- --name Joseph`

- **문제: 실행 위치가 잘못되어 빌드/실행 실패**
  - **원인**: 프로젝트 루트나 해당 크레이트 디렉터리가 아님.
  - **해결**: 루트(`/Users/joseph/RustStudy`) 또는 대상 크레이트 디렉터리(`apps/hello`)에서 명령 실행.

- **문제: 알 수 없는 빌드 오류/캐시 문제**
  - **해결**: 루트에서 `cargo clean` 후 다시 `cargo build`.

- **문제: 포매터/린터가 없음**
  - **해결**: `rustup component add rustfmt clippy` 후 `cargo fmt`, `cargo clippy` 실행.

---

### 샘플 앱(`hello`) 사용 예시
```bash
# 루트에서
cd /Users/joseph/RustStudy
cargo run --bin hello -- --name Joseph
# 출력: Hello, Joseph!
```

---

### 참고 링크
- 러스트 문서: `https://doc.rust-lang.org`
- Cargo 책: `https://doc.rust-lang.org/cargo/`
- Rust by Example: `https://doc.rust-lang.org/rust-by-example/`

---

### 다음 단계 아이디어
- `hello`에 서브커맨드 추가(`clap`): `hello greet --name ...`
- `tokio`로 비동기 작업 실습: 타이머, 파일/네트워크 I/O
- `tests/` 디렉터리에 통합 테스트 추가

행운을 빕니다! 🎯
