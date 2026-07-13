// 이 함수는 냉장고에 아이스크림이 얼마나 남았는지 반환합니다.
// 24시간제 기준 22시 전에는 5스쿱이 남아 있습니다. 22시가 되면 누군가 모두
// 먹으므로 하나도 남지 않습니다(값 0). `hour_of_day`가 23보다 크면 `None`을
// 반환하세요.
fn maybe_ice_cream(hour_of_day: u16) -> Option<u16> {
    // TODO: 함수 본문을 완성하세요.
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_value() {
        // TODO: 이 테스트를 고치세요. Option에 들어 있는 값은 어떻게 얻을까요?
        let ice_creams = maybe_ice_cream(12);

        assert_eq!(ice_creams, 5); // 이 줄은 변경하지 마세요.
    }

    #[test]
    fn check_ice_cream() {
        assert_eq!(maybe_ice_cream(0), Some(5));
        assert_eq!(maybe_ice_cream(9), Some(5));
        assert_eq!(maybe_ice_cream(18), Some(5));
        assert_eq!(maybe_ice_cream(22), Some(0));
        assert_eq!(maybe_ice_cream(23), Some(0));
        assert_eq!(maybe_ice_cream(24), None);
        assert_eq!(maybe_ice_cream(25), None);
    }
}
