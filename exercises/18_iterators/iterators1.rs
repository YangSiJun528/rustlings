// 컬렉션의 원소를 대상으로 연산할 때 반복자는 필수적입니다. 이 모듈에서는 반복자를
// 사용하는 구조와 반복 가능한 컬렉션의 원소를 순회하는 방법을 익힙니다.

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    #[test]
    fn iterators() {
        let my_fav_fruits = ["banana", "custard apple", "avocado", "peach", "raspberry"];

        // TODO: 배열을 순회하는 반복자를 만드세요.
        let mut fav_fruits_iterator = todo!();

        assert_eq!(fav_fruits_iterator.next(), Some(&"banana"));
        assert_eq!(fav_fruits_iterator.next(), todo!()); // TODO: `todo!()`를 바꾸세요.
        assert_eq!(fav_fruits_iterator.next(), Some(&"avocado"));
        assert_eq!(fav_fruits_iterator.next(), todo!()); // TODO: `todo!()`를 바꾸세요.
        assert_eq!(fav_fruits_iterator.next(), Some(&"raspberry"));
        assert_eq!(fav_fruits_iterator.next(), todo!()); // TODO: `todo!()`를 바꾸세요.
    }
}
