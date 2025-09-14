// 5강: 제어 흐름(if, loop, while, for)
// 참고: https://doc.rust-kr.org/ch03-05-control-flow.html
// 실행:
//   rustc /Users/joseph/RustStudy/lessons/lesson05_control_flow.rs -o /Users/joseph/RustStudy/target/lesson05
//   /Users/joseph/RustStudy/target/lesson05

fn main() {
    let n = 3;
    if n % 2 == 0 {
        println!("even");
    } else {
        println!("odd");
    }

    // loop는 무한 루프, break로 탈출 가능. 값 반환도 가능
    let val = loop {
        break n * 2;
    };
    println!("val = {}", val);

    let mut i = 0;
    while i < 3 {
        println!("i = {}", i);
        i += 1;
    }

    for x in [10, 20, 30] {
        println!("x = {}", x);
    }
}


