trait Licensed {
    // TODO: 아래 두 구조체 같은 구현체가 함수를 반복하지 않고 기본 동작을 공유할 수
    // 있도록 `licensing_info`의 기본 구현을 추가하세요.
    // 기본 라이선스 정보는 문자열 "Default license"여야 합니다.
    fn licensing_info(&self) -> String;
}

struct SomeSoftware {
    version_number: i32,
}

struct OtherSoftware {
    version_number: String,
}

impl Licensed for SomeSoftware {} // 이 줄은 변경하지 마세요.
impl Licensed for OtherSoftware {} // 이 줄은 변경하지 마세요.

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_licensing_info_the_same() {
        let licensing_info = "Default license";
        let some_software = SomeSoftware { version_number: 1 };
        let other_software = OtherSoftware {
            version_number: "v2.0.0".to_string(),
        };
        assert_eq!(some_software.licensing_info(), licensing_info);
        assert_eq!(other_software.licensing_info(), licensing_info);
    }
}
