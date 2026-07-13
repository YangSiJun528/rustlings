struct ColorRegularStruct {
    // TODO: `regular_structs` 테스트가 기대하는 필드를 추가하세요.
    // 필드의 타입은 무엇이어야 할까요? RGB 색상의 최솟값과 최댓값은 얼마일까요?
}

struct ColorTupleStruct(/* TODO: `tuple_structs` 테스트가 기대하는 필드를 추가하세요 */);

#[derive(Debug)]
struct UnitStruct;

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_structs() {
        // TODO: 일반 구조체의 인스턴스를 만드세요.
        // let green =

        assert_eq!(green.red, 0);
        assert_eq!(green.green, 255);
        assert_eq!(green.blue, 0);
    }

    #[test]
    fn tuple_structs() {
        // TODO: 튜플 구조체의 인스턴스를 만드세요.
        // let green =

        assert_eq!(green.0, 0);
        assert_eq!(green.1, 255);
        assert_eq!(green.2, 0);
    }

    #[test]
    fn unit_structs() {
        // TODO: 유닛 구조체의 인스턴스를 만드세요.
        // let unit_struct =
        let message = format!("{unit_struct:?}s are fun!");

        assert_eq!(message, "UnitStructs are fun!");
    }
}
