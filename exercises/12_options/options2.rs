fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    #[test]
    fn simple_option() {
        let target = "rustlings";
        let optional_target = Some(target);

        // TODO: 값이 `Some`인 if-let 구문으로 만드세요.
        word = optional_target {
            assert_eq!(word, target);
        }
    }

    #[test]
    fn layered_option() {
        let range = 10;
        let mut optional_integers: Vec<Option<i8>> = vec![None];

        for i in 1..=range {
            optional_integers.push(Some(i));
        }

        let mut cursor = range;

        // TODO: while-let 구문으로 만드세요. `Vec::pop()`은 `Option`을 한 겹 더
        // 추가한다는 점을 기억하세요. if-let과 while-let 구문에서 중첩 패턴
        // 매칭을 할 수 있습니다.
        integer = optional_integers.pop() {
            assert_eq!(integer, cursor);
            cursor -= 1;
        }

        assert_eq!(cursor, 0);
    }
}
