// 1강: 개발 환경과 첫 프로그램
// 참고: https://doc.rust-kr.org/ (The Rust Programming Language 한국어)
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson01_hello.rs -o /Users/joseph/RustStudy/target/lesson01
//   /Users/joseph/RustStudy/target/lesson01

fn main() {
    // println!은 매크로입니다. 느낌표로 식별합니다.
    println!("Hello, Rust! 👋");

    // 문자열 리터럴은 &str 타입(불변 문자열 슬라이스)입니다.
    let who: &str = "Rustacean";
    println!("Hi, {}!", who);
}


