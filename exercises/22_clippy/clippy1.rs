// Clippy는 코드를 분석하는 린트 모음으로, 흔한 실수를 찾아내고 Rust 코드를
// 개선하도록 돕습니다.
//
// 이 연습문제에서는 Clippy 경고가 있으면 코드 컴파일이 실패합니다. 출력에 표시된
// Clippy의 제안을 확인하여 연습문제를 푸세요.

fn main() {
    // TODO: 이 줄의 Clippy 린트를 고치세요.
    let pi = 3.14;
    let radius: f32 = 5.0;

    let area = pi * radius.powi(2);

    println!("반지름이 {radius:.2}인 원의 넓이는 {area:.5}입니다");
}
