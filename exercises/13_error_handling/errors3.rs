// 이전 연습문제에서 완성한 `total_cost` 함수를 사용하려는 프로그램이지만
// 동작하지 않습니다! 왜 그럴까요? 어떻게 고쳐야 할까요?

use std::num::ParseIntError;

// 이 함수는 변경하지 마세요.
fn total_cost(item_quantity: &str) -> Result<i32, ParseIntError> {
    let processing_fee = 1;
    let cost_per_item = 5;
    let qty = item_quantity.parse::<i32>()?;

    Ok(qty * cost_per_item + processing_fee)
}

// TODO: `main` 함수의 시그니처와 본문을 변경하여 컴파일러 에러를 고치세요.
fn main() {
    let mut tokens = 100;
    let pretend_user_input = "8";

    // 이 줄은 변경하지 마세요.
    let cost = total_cost(pretend_user_input)?;

    if cost > tokens {
        println!("그만큼 살 토큰이 없습니다!");
    } else {
        tokens -= cost;
        println!("이제 {tokens}토큰이 남았습니다.");
    }
}
