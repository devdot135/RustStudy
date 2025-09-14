// 8강: 소유권 2(참조와 대여)
// 참고: https://doc.rust-kr.org/ch04-02-references-and-borrowing.html
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson08_ownership2.rs -o /Users/joseph/RustStudy/target/lesson08
//   /Users/joseph/RustStudy/target/lesson08

fn main() {
    let mut s = String::from("rust");

    // 불변 참조는 여러 개 가능
    let r1 = &s;
    let r2 = &s;
    println!("{}, {}", r1, r2);

    // 가변 참조는 동시에 1개만
    let r3 = &mut s;
    r3.push('!');
    println!("{}", r3);

    // r1, r2는 더 이상 사용하지 않음(스코프상 이후 사용 금지)
}


