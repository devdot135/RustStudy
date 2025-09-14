// 10강: 문자열과 UTF-8
// 참고: https://doc.rust-kr.org/ch08-02-strings.html
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson10_strings.rs -o /Users/joseph/RustStudy/target/lesson10
//   /Users/joseph/RustStudy/target/lesson10

fn main() {
    let mut s = String::from("한글");
    s.push_str("🦀");
    println!("{} (len={} bytes)", s, s.len());

    // 바이트 인덱싱 불가: UTF-8 단위가 가변 길이
    // 안전한 슬라이스는 바이트 경계 유효성 주의
    let hello = "Здравствуйте"; // 러시아어
    let sub = &hello[0..4]; // 유효한 바이트 경계(2글자)
    println!("sub='{}'", sub);
}


