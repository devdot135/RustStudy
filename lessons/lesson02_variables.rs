// 2강: 변수, 가변성, 상수, 섀도잉
// 참고: https://doc.rust-kr.org/ch03-01-variables-and-mutability.html
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson02_variables.rs -o /Users/joseph/RustStudy/target/lesson02
//   /Users/joseph/RustStudy/target/lesson02

fn main() {
    // 기본은 불변(immutable)
    let x = 10; // 타입 추론: i32
    println!("x = {}", x);

    // 가변성(mutability)
    let mut y = 5; // 가변 변수는 mut 키워드 필요
    y = y + 1;
    println!("y = {}", y);

    // 상수(const): 항상 타입 명시, 컴파일 타임 바인딩
    const MAX_POINTS: u32 = 100_000;
    println!("MAX_POINTS = {}", MAX_POINTS);

    // 섀도잉(shadowing): 같은 이름으로 새 바인딩 생성
    let x = x + 1; // 이전 x는 가려지고, 새로운 x가 생성됨
    let x = x * 2;
    println!("shadowed x = {}", x);
}


