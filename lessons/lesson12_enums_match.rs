// 12강: 열거형과 패턴 매칭
// 참고: https://doc.rust-kr.org/ch06-00-enums.html
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson12_enums_match.rs -o /Users/joseph/RustStudy/target/lesson12
//   /Users/joseph/RustStudy/target/lesson12

enum Message {
    Quit,
    Echo(String),
    Move { x: i32, y: i32 },
}

fn process(msg: Message) {
    match msg {
        Message::Quit => println!("quit"),
        Message::Echo(s) => println!("echo: {}", s),
        Message::Move { x, y } => println!("move to ({}, {})", x, y),
    }
}

fn main() {
    process(Message::Echo("hi".into()));
    process(Message::Move { x: 3, y: 5 });
    process(Message::Quit);
}


