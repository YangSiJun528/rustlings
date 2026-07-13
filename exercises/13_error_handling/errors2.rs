// 토큰으로 아이템을 사는 게임을 만든다고 합시다. 모든 아이템의 가격은 5토큰이고,
// 구매할 때마다 처리 수수료 1토큰이 붙습니다. 플레이어가 사고 싶은 아이템 수를
// 입력하면 `total_cost` 함수가 총비용을 계산합니다. 수량은 플레이어가 입력하므로
// 문자열로 받습니다. 숫자가 아닌 값을 입력했을 수도 있습니다!
//
// 현재 이 함수는 에러를 전혀 처리하지 않습니다. 숫자가 아닌 문자열로 `total_cost`
// 함수를 호출하면 `ParseIntError`를 반환하게 해야 합니다. 이 경우 곱셈과 덧셈을
// 시도하지 말고 함수에서 즉시 해당 에러를 반환하려고 합니다.
//
// 올바른 구현 방법이 두 가지 이상 있지만, 그중 하나가 훨씬 짧습니다!

use std::num::ParseIntError;

fn total_cost(item_quantity: &str) -> Result<i32, ParseIntError> {
    let processing_fee = 1;
    let cost_per_item = 5;

    // TODO: 위에서 설명한 대로 에러를 처리하세요.
    let qty = item_quantity.parse::<i32>();

    Ok(qty * cost_per_item + processing_fee)
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::IntErrorKind;

    #[test]
    fn item_quantity_is_a_valid_number() {
        assert_eq!(total_cost("34"), Ok(171));
    }

    #[test]
    fn item_quantity_is_an_invalid_number() {
        assert_eq!(
            total_cost("beep boop").unwrap_err().kind(),
            &IntErrorKind::InvalidDigit,
        );
    }
}
