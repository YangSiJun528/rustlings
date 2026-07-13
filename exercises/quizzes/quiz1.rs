// 다음 절에 관한 퀴즈입니다.
// - 변수
// - 함수
// - If 표현식
//
// Mary가 사과를 삽니다. 사과 가격은 다음과 같이 계산합니다.
// - 사과 한 개는 2 rustbucks입니다.
// - Mary가 사과를 40개보다 많이 사면 전체 주문에서 사과 한 개의 가격이
//   1 rustbuck으로 내려갑니다!

// TODO: 구매 수량을 받아 사과 주문 가격을 계산하는 함수를 작성하세요.
// fn calculate_price_of_apples(???) -> ??? { ??? }

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

// 테스트는 변경하지 마세요!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_test() {
        assert_eq!(calculate_price_of_apples(35), 70);
        assert_eq!(calculate_price_of_apples(40), 80);
        assert_eq!(calculate_price_of_apples(41), 41);
        assert_eq!(calculate_price_of_apples(65), 65);
    }
}
