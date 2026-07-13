// TODO: 비공개 함수 호출과 관련된 컴파일러 에러를 고치세요.
mod sausage_factory {
    // 이 모듈 밖에서는 아무도 이 함수를 볼 수 없게 하세요!
    fn get_secret_recipe() -> String {
        String::from("Ginger")
    }

    fn make_sausage() {
        get_secret_recipe();
        println!("소시지!");
    }
}

fn main() {
    sausage_factory::make_sausage();
}
