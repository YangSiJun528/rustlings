fn bigger(a: i32, b: i32) -> i32 {
    // TODO: 더 큰 수를 반환하도록 이 함수를 완성하세요!
    // 두 수가 같으면 어느 것을 반환해도 됩니다.
    // 다음은 사용하지 마세요.
    // - 다른 함수 호출
    // - 추가 변수
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

// 지금은 이 부분을 신경 쓰지 않아도 됩니다 :)
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_is_bigger_than_eight() {
        assert_eq!(10, bigger(10, 8));
    }

    #[test]
    fn fortytwo_is_bigger_than_thirtytwo() {
        assert_eq!(42, bigger(32, 42));
    }

    #[test]
    fn equal_numbers() {
        assert_eq!(42, bigger(42, 42));
    }
}
