#![allow(clippy::ptr_arg)]

// TODO: 참조자(`&` 문자)를 추가하거나 제거하는 것 외에는 아무것도 변경하지 말고
// 컴파일러 에러를 고치세요.

// 소유권을 가져오면 안 됩니다.
fn get_char(data: String) -> char {
    data.chars().last().unwrap()
}

// 소유권을 가져와야 합니다.
fn string_uppercase(mut data: &String) {
    data = data.to_uppercase();

    println!("{data}");
}

fn main() {
    let data = "Rust is great!".to_string();

    get_char(data);

    string_uppercase(&data);
}
