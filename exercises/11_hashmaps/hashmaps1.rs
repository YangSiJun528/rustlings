// 해시맵 형태의 과일 바구니를 정의해야 합니다. 키는 과일 이름을, 값은 바구니에
// 든 해당 과일의 개수를 나타냅니다. 서로 다른 과일을 세 종류 이상(예: 사과,
// 바나나, 망고) 넣고 모든 과일의 합계가 5개 이상이 되게 하세요.

use std::collections::HashMap;

fn fruit_basket() -> HashMap<String, u32> {
    // TODO: 해시맵을 선언하세요.
    // let mut basket =

    // 바나나 두 개는 이미 넣어 두었습니다 :)
    basket.insert(String::from("banana"), 2);

    // TODO: 바구니에 과일을 더 넣으세요.

    basket
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_least_three_types_of_fruits() {
        let basket = fruit_basket();
        assert!(basket.len() >= 3);
    }

    #[test]
    fn at_least_five_fruits() {
        let basket = fruit_basket();
        assert!(basket.values().sum::<u32>() >= 5);
    }
}
