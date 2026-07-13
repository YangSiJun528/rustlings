fn main() {
    my_macro!();
}

// TODO: 이 매크로 정의 전체를 옮겨 컴파일러 에러를 고치세요.
macro_rules! my_macro {
    () => {
        println!("내 매크로를 확인해 보세요!");
    };
}
