// Clippy의 유용성을 확인할 수 있는 간단한 수정 사항이 더 있습니다 📎
// TODO: 모든 Clippy 린트를 고치세요.

#[rustfmt::skip]
#[allow(unused_variables, unused_assignments)]
fn main() {
    let my_option: Option<&str> = None;
    // `my_option`의 값을 모른다고 가정합니다.
    // `Some`이면 그 값을 출력하려고 합니다.
    if my_option.is_none() {
        println!("{}", my_option.unwrap());
    }

    let my_arr = &[
        -1, -2, -3
        -4, -5, -6
    ];
    println!("내 배열입니다: {my_arr:?}");

    let my_empty_vec = vec![1, 2, 3, 4, 5].resize(0, 5);
    println!("이 Vec은 비어 있습니다: {my_empty_vec:?}");

    let mut value_a = 45;
    let mut value_b = 66;
    // 두 값을 서로 바꿔 봅시다!
    value_a = value_b;
    value_b = value_a;
    println!("value a: {value_a}; value b: {value_b}");
}
