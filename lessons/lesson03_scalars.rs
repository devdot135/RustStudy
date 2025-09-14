// 3강: 스칼라 타입(정수, 부동소수, 불리언, 문자)
// 참고: https://doc.rust-kr.org/ch03-02-data-types.html
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson03_scalars.rs -o /Users/joseph/RustStudy/target/lesson03
//   /Users/joseph/RustStudy/target/lesson03

fn main() {
    // 정수: 기본 i32
    let a: i32 = -42;
    let b: u64 = 42;
    // 리터럴 표기: 1_000 처럼 가독성용 구분 가능
    let c = 1_000i128; // 접미사로 타입 지정
    println!("a={}, b={}, c={}", a, b, c);

    // 부동소수: 기본 f64
    let pi = 3.141592653589793f64;
    let e: f32 = 2.71828;
    println!("pi={}, e={}", pi, e);

    // 불리언
    let t: bool = true;
    let f = false; // 타입 추론
    println!("t={}, f={}", t, f);

    // 문자: 유니코드 스칼라 값
    let ch: char = '한';
    let emoji = '🦀';
    println!("ch={}, emoji={}", ch, emoji);
}


