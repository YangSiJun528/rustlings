// 비트 시프트로 2의 거듭제곱을 계산합니다.
// `1 << n`은 "2의 n제곱"과 같습니다.
fn power_of_2(n: u8) -> u64 {
    1 << n
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn you_can_assert_eq() {
        // TODO: 몇 가지 값으로 `power_of_2` 함수를 테스트하세요.
        assert_eq!();
        assert_eq!();
        assert_eq!();
        assert_eq!();
    }
}
