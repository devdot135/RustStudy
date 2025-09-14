// 4강: 복합 타입(튜플, 배열, 슬라이스, 문자열)
// 참고: https://doc.rust-kr.org/ch03-02-data-types.html#%ED%8A%9C%ED%94%8C
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson04_compounds.rs -o /Users/joseph/RustStudy/target/lesson04
//   /Users/joseph/RustStudy/target/lesson04

fn main() {
    // 튜플: 서로 다른 타입의 집합
    let person: (&str, u32) = ("Alice", 30);
    println!("name={}, age={}", person.0, person.1);

    // 배열: 고정 길이, 동일 타입
    let arr: [i32; 3] = [1, 2, 3];
    println!("arr[0] = {}", arr[0]);

    // 슬라이스: 연속 데이터의 뷰
    let slice: &[i32] = &arr[0..2]; // [1, 2]
    println!("slice len = {}, first = {}", slice.len(), slice[0]);

    // 문자열: String(가변 소유), &str(불변 슬라이스)
    let mut s: String = String::from("Hello");
    s.push_str(", world");
    let part: &str = &s[0..5]; // 바이트 경계 유의(UTF-8)
    println!("s='{}', part='{}'", s, part);
}


