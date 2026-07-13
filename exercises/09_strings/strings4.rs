// 이 함수 호출을 `string_slice` 또는 `string` 호출로 바꿔야 합니다.
fn placeholder() {}

fn string_slice(arg: &str) {
    println!("{arg}");
}

fn string(arg: String) {
    println!("{arg}");
}

// TODO: 아래 값 가운데 일부는 `String`이고 일부는 `&str`입니다.
// 각 값의 타입을 판단하여 `placeholder(…)`를 `string_slice(…)` 또는
// `string(…)`으로 바꾸세요.
fn main() {
    placeholder("blue");

    placeholder("red".to_string());

    placeholder(String::from("hi"));

    placeholder("rust is fun!".to_owned());

    placeholder("nice weather".into());

    placeholder(format!("Interpolation {}", "Station"));

    // 경고: 문자 인덱싱이 아니라 바이트 인덱싱입니다.
    // 문자 인덱싱에는 `s.chars().nth(INDEX)`를 사용할 수 있습니다.
    placeholder(&String::from("abc")[0..1]);

    placeholder("  hello there ".trim());

    placeholder("Happy Monday!".replace("Mon", "Tues"));

    placeholder("mY sHiFt KeY iS sTiCkY".to_lowercase());
}
