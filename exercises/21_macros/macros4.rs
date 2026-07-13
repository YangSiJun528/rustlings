// TODO: 문자 한두 개를 추가하여 컴파일러 에러를 고치세요.
#[rustfmt::skip]
macro_rules! my_macro {
    () => {
        println!("내 매크로를 확인해 보세요!");
    }
    ($val:expr) => {
        println!("이 다른 매크로도 살펴보세요: {}", $val);
    }
}

fn main() {
    my_macro!();
    my_macro!(7777);
}
