// TODO: 이 함수는 변경하지 말고 `main` 함수의 컴파일러 에러를 고치세요.
fn is_a_color_word(attempt: &str) -> bool {
    attempt == "green" || attempt == "blue" || attempt == "red"
}

fn main() {
    let word = String::from("green"); // 이 줄은 변경하지 마세요.

    if is_a_color_word(word) {
        println!("제가 아는 색상 단어입니다!");
    } else {
        println!("제가 아는 색상 단어가 아닙니다.");
    }
}
