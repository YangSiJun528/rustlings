// 다음 절에 관한 퀴즈입니다.
// - 문자열
// - 벡터
// - 이동 시맨틱
// - 모듈
// - 열거형
//
// 함수 형태의 작은 기계를 만들어 봅시다. 문자열과 명령의 목록을 입력으로 줍니다.
// 명령은 문자열에 적용할 동작을 결정하며 다음 중 하나입니다.
// - 문자열을 대문자로 바꾸기
// - 문자열 양쪽 끝의 공백 제거하기
// - 문자열에 "bar"를 지정된 횟수만큼 붙이기
//
// 정확한 형식은 다음과 같습니다.
// - 입력은 원소가 두 개인 튜플의 벡터입니다. 첫 번째 원소는 문자열이고 두 번째는 명령입니다.
// - 출력은 문자열 벡터입니다.

enum Command {
    Uppercase,
    Trim,
    Append(usize),
}

mod my_module {
    use super::Command;

    // TODO: 위에서 설명한 대로 함수를 완성하세요.
    // pub fn transformer(input: ???) -> ??? { ??? }
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    // TODO: `transformer`를 스코프로 가져오려면 무엇을 가져와야 할까요?
    // use ???;
    use super::Command;

    #[test]
    fn it_works() {
        let input = vec![
            ("hello".to_string(), Command::Uppercase),
            (" all roads lead to rome! ".to_string(), Command::Trim),
            ("foo".to_string(), Command::Append(1)),
            ("bar".to_string(), Command::Append(5)),
        ];
        let output = transformer(input);

        assert_eq!(
            output,
            [
                "HELLO",
                "all roads lead to rome!",
                "foobar",
                "barbarbarbarbarbar",
            ]
        );
    }
}
