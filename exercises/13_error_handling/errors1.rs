// TODO: 이 함수에 빈 문자열을 전달하면 이름표에 출력할 텍스트를 만들지 않습니다.
// 단순히 `None`을 반환하는 대신 무엇이 문제인지 설명하면 더 좋을 것입니다. 다행히
// Rust에는 에러 상태를 표현할 수 있는 `Option`과 비슷한 구조가 있습니다. 함수
// 시그니처와 본문을 변경하여 `Option<String>` 대신 `Result<String, String>`을
// 반환하게 하세요.
fn generate_nametag_text(name: String) -> Option<String> {
    if name.is_empty() {
        // 빈 이름은 허용하지 않습니다.
        None
    } else {
        Some(format!("Hi! My name is {name}"))
    }
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_nametag_text_for_a_nonempty_name() {
        assert_eq!(
            generate_nametag_text("Beyoncé".to_string()).as_deref(),
            Ok("Hi! My name is Beyoncé"),
        );
    }

    #[test]
    fn explains_why_generating_nametag_text_fails() {
        assert_eq!(
            generate_nametag_text(String::new())
                .as_ref()
                .map_err(|e| e.as_str()),
            Err("Empty names aren't allowed"),
        );
    }
}
