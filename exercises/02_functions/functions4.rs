// 이 가게에서는 가격이 짝수이면 10 Rustbucks를, 홀수이면 3 Rustbucks를
// 할인해 주는 행사를 진행하고 있습니다.
// 함수 본문 자체는 신경 쓰지 마세요. 지금은 시그니처만 살펴봅니다.

fn is_even(num: i64) -> bool {
    num % 2 == 0
}

// TODO: 함수 시그니처를 고치세요.
fn sale_price(price: i64) -> {
    if is_even(price) {
        price - 10
    } else {
        price - 3
    }
}

fn main() {
    let original_price = 51;
    println!("할인 가격은 {}입니다", sale_price(original_price));
}
