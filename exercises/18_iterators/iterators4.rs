fn factorial(num: u64) -> u64 {
    // TODO: `1 * 2 * 3 * … * num`으로 정의되는 `num`의 팩토리얼을
    // 반환하도록 이 함수를 완성하세요.
    // https://en.wikipedia.org/wiki/Factorial
    //
    // 다음은 사용하지 마세요.
    // - 조기 반환(`return` 키워드 명시적 사용)
    // 가급적 다음은 사용하지 마세요.
    // - 명령형 반복문(for/while)
    // - 추가 변수
    // 더 어려운 도전을 원한다면 다음도 사용하지 마세요.
    // - 재귀
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factorial_of_0() {
        assert_eq!(factorial(0), 1);
    }

    #[test]
    fn factorial_of_1() {
        assert_eq!(factorial(1), 1);
    }
    #[test]
    fn factorial_of_2() {
        assert_eq!(factorial(2), 2);
    }

    #[test]
    fn factorial_of_4() {
        assert_eq!(factorial(4), 24);
    }
}
