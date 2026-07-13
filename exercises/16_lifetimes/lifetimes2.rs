// 이 함수는 변경하지 마세요.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    // TODO: 한 줄을 옮겨 컴파일러 에러를 고치세요.

    let string1 = String::from("long string is long");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(&string1, &string2);
    }
    println!("가장 긴 문자열은 '{result}'입니다");
}
