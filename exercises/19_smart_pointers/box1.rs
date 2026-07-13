// Rust는 컴파일 타임에 타입이 차지하는 공간의 크기를 알아야 합니다. 값이 같은 타입의
// 다른 값을 자신의 일부로 가질 수 있는 재귀 타입에서는 이것이 문제가 됩니다. 이 문제를
// 피하려면 데이터를 힙에 저장하는 스마트 포인터인 `Box`로 재귀 타입을 감쌀 수 있습니다.
//
// 이 연습문제에서 구현할 재귀 타입은 함수형 프로그래밍 언어에서 자주 볼 수 있는 데이터
// 구조인 "cons 리스트"입니다. cons 리스트의 각 아이템은 현재 아이템의 값과 다음
// 아이템이라는 두 원소를 담습니다. 마지막 아이템은 `Nil`이라는 값입니다.

// TODO: 코드가 컴파일되도록 열거형 정의에 `Box`를 사용하세요.
#[derive(PartialEq, Debug)]
enum List {
    Cons(i32, List),
    Nil,
}

// TODO: 빈 cons 리스트를 만드세요.
fn create_empty_list() -> List {
    todo!()
}

// TODO: 비어 있지 않은 cons 리스트를 만드세요.
fn create_non_empty_list() -> List {
    todo!()
}

fn main() {
    println!("빈 cons 리스트입니다: {:?}", create_empty_list());
    println!(
        "비어 있지 않은 cons 리스트입니다: {:?}",
        create_non_empty_list(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_empty_list() {
        assert_eq!(create_empty_list(), List::Nil);
    }

    #[test]
    fn test_create_non_empty_list() {
        assert_ne!(create_empty_list(), create_non_empty_list());
    }
}
