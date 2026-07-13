// 테스트는 코드가 의도한 대로 동작하는지 확인하는 데 중요합니다.

fn is_even(n: i64) -> bool {
    n % 2 == 0
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    // TODO: `is_even`을 가져오세요. 와일드카드로 바깥쪽 모듈의 모든 것을
    // 가져올 수 있습니다.

    #[test]
    fn you_can_assert() {
        // TODO: 몇 가지 값으로 `is_even` 함수를 테스트하세요.
        assert!();
        assert!();
    }
}
