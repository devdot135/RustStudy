// 9강: 수명(Lifetime) 기초
// 참고: https://doc.rust-kr.org/ch10-03-lifetime-syntax.html
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson09_lifetimes.rs -o /Users/joseph/RustStudy/target/lesson09
//   /Users/joseph/RustStudy/target/lesson09

// 두 문자열 슬라이스 중 더 긴 쪽을 반환
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let s1 = String::from("abcd");
    let s2 = "xyz";
    let res = longest(s1.as_str(), s2);
    println!("longest = {}", res);
}


