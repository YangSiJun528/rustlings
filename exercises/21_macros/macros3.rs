// TODO: 매크로 정의를 이 모듈 밖으로 꺼내지 말고 컴파일러 에러를 고치세요.
mod macros {
    macro_rules! my_macro {
        () => {
            println!("내 매크로를 확인해 보세요!");
        };
    }
}

fn main() {
    my_macro!();
}
