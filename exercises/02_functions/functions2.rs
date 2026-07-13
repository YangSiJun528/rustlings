// TODO: 콜론 `:` 뒤에 빠진 인수 `num`의 타입을 추가하세요.
fn call_me(num:) {
    for i in 0..num {
        println!("따르릉! {}번째 전화", i + 1);
    }
}

fn main() {
    call_me(3);
}
