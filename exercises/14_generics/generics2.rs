// 이 강력한 래퍼는 양의 정숫값을 저장할 수 있습니다.
// TODO: 어떤 타입이든 감쌀 수 있도록 제네릭을 사용해 다시 작성하세요.
struct Wrapper {
    value: u32,
}

// TODO: 감싼 값에 대해 제네릭이 되도록 구조체 구현을 수정하세요.
impl Wrapper {
    fn new(value: u32) -> Self {
        Wrapper { value }
    }
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_u32_in_wrapper() {
        assert_eq!(Wrapper::new(42).value, 42);
    }

    #[test]
    fn store_str_in_wrapper() {
        assert_eq!(Wrapper::new("Foo").value, "Foo");
    }
}
