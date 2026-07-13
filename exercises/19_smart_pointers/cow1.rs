// 이 연습문제에서는 `Cow`(Clone-On-Write) 스마트 포인터를 살펴봅니다. `Cow`는
// 빌린 데이터를 감싸 불변 접근을 제공하고 변경이나 소유권이 필요할 때 데이터를 늦게
// 복제합니다. 이 타입은 `Borrow` 트레이트를 통해 일반적인 빌린 데이터와 동작하도록
// 설계되었습니다.

use std::borrow::Cow;

fn abs_all(input: &mut Cow<[i32]>) {
    for ind in 0..input.len() {
        let value = input[ind];
        if value < 0 {
            // 아직 소유하지 않았다면 벡터로 복제합니다.
            input.to_mut()[ind] = -value;
        }
    }
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_mutation() {
        // `input`을 변경해야 하므로 복제가 발생합니다.
        let vec = vec![-1, 0, 1];
        let mut input = Cow::from(&vec);
        abs_all(&mut input);
        assert!(matches!(input, Cow::Owned(_)));
    }

    #[test]
    fn reference_no_mutation() {
        // `input`을 변경할 필요가 없으므로 복제가 발생하지 않습니다.
        let vec = vec![0, 1, 2];
        let mut input = Cow::from(&vec);
        abs_all(&mut input);
        // TODO: `todo!()`를 `Cow::Owned(_)` 또는 `Cow::Borrowed(_)`로 바꾸세요.
        assert!(matches!(input, todo!()));
    }

    #[test]
    fn owned_no_mutation() {
        // `&` 없이 `vec`을 전달하여 `Cow`가 직접 소유하게 할 수도 있습니다. 이 경우
        // 모든 수가 이미 절댓값이라 변경이 없고 복제도 없습니다. 하지만 처음부터 빌린
        // 적이 없으므로 결과는 여전히 소유한 값입니다.
        let vec = vec![0, 1, 2];
        let mut input = Cow::from(vec);
        abs_all(&mut input);
        // TODO: `todo!()`를 `Cow::Owned(_)` 또는 `Cow::Borrowed(_)`로 바꾸세요.
        assert!(matches!(input, todo!()));
    }

    #[test]
    fn owned_mutation() {
        // 모든 수가 절댓값이 아니어서 변경이 발생하는 경우도 마찬가지입니다. 이때
        // `abs_all` 함수의 `to_mut()` 호출은 이전과 같은 데이터의 참조자를 반환합니다.
        let vec = vec![-1, 0, 1];
        let mut input = Cow::from(vec);
        abs_all(&mut input);
        // TODO: `todo!()`를 `Cow::Owned(_)` 또는 `Cow::Borrowed(_)`로 바꾸세요.
        assert!(matches!(input, todo!()));
    }
}
