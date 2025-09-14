// 7강: 소유권 1(이동, 복사, 드롭)
// 참고: https://doc.rust-kr.org/ch04-01-what-is-ownership.html
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson07_ownership1.rs -o /Users/joseph/RustStudy/target/lesson07
//   /Users/joseph/RustStudy/target/lesson07

fn takes_ownership(s: String) {
    println!("taken: {}", s);
} // s는 여기서 드롭됨

fn makes_copy(n: i32) {
    println!("copied: {}", n);
}

fn main() {
    let s = String::from("hello"); // 힙에 데이터
    takes_ownership(s); // s 이동 -> 더 이상 사용 불가
    // println!("{}", s); // 컴파일 에러

    let n = 10; // Copy 트레이트(i32)
    makes_copy(n); // n은 그대로 사용 가능
    println!("n still = {}", n);
}


