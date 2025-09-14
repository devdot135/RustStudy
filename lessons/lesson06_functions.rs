// 6강: 함수와 표현식
// 참고: https://doc.rust-kr.org/ch03-03-how-functions-work.html
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson06_functions.rs -o /Users/joseph/RustStudy/target/lesson06
//   /Users/joseph/RustStudy/target/lesson06

fn add(a: i32, b: i32) -> i32 {
    // 세미콜론이 없으면 표현식 반환
    a + b
}

fn main() {
    let result = add(3, 4);
    println!("3 + 4 = {}", result);

    // 블록 표현식: 마지막 식의 값이 블록의 값
    let x = {
        let y = 2;
        y * 3 // 세미콜론 없음
    };
    println!("x = {}", x);
}


