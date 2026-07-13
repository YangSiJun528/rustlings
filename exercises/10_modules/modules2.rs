// `use`와 `as` 키워드로 모듈 경로를 스코프로 가져오고 새 이름을 붙일 수 있습니다.

mod delicious_snacks {
    // TODO: 다음 두 `use` 구문을 고쳐서 추가하세요.
    // use self::fruits::PEAR as ???;
    // use self::veggies::CUCUMBER as ???;

    mod fruits {
        pub const PEAR: &str = "Pear";
        pub const APPLE: &str = "Apple";
    }

    mod veggies {
        pub const CUCUMBER: &str = "Cucumber";
        pub const CARROT: &str = "Carrot";
    }
}

fn main() {
    println!(
        "좋아하는 간식: {}와 {}",
        delicious_snacks::fruit,
        delicious_snacks::veggie,
    );
}
