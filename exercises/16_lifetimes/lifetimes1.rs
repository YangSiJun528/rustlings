// Rust 컴파일러는 주어진 참조자가 유효한지 검사하는 방법을 알아야 합니다. 그래야
// 참조자가 사용되기 전에 스코프를 벗어날 위험을 프로그래머에게 알려 줄 수 있습니다.
// 참조자는 대여한 값이며 자체 데이터를 소유하지 않는다는 점을 기억하세요. 소유자가
// 스코프를 벗어나면 어떻게 될까요?

// TODO: 함수 시그니처를 수정하여 컴파일러 에러를 고치세요.
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        assert_eq!(longest("abcd", "123"), "abcd");
        assert_eq!(longest("abc", "1234"), "1234");
    }
}
