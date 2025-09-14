// 11강: 구조체와 메서드
// 참고: https://doc.rust-kr.org/ch05-00-structs.html
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson11_structs.rs -o /Users/joseph/RustStudy/target/lesson11
//   /Users/joseph/RustStudy/target/lesson11

struct User {
    name: String,
    active: bool,
}

impl User {
    fn new(name: impl Into<String>) -> Self { Self { name: name.into(), active: true } }
    fn deactivate(&mut self) { self.active = false; }
    fn is_active(&self) -> bool { self.active }
}

fn main() {
    let mut u = User::new("Alice");
    println!("active? {}", u.is_active());
    u.deactivate();
    println!("active? {}", u.is_active());
}


