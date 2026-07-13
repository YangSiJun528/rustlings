trait AppendBar {
    fn append_bar(self) -> Self;
}

// TODO: 문자열 벡터에 `AppendBar` 트레이트를 구현하세요.
// `append_bar`는 문자열 "Bar"를 벡터에 추가해야 합니다.

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_vec_pop_eq_bar() {
        let mut foo = vec![String::from("Foo")].append_bar();
        assert_eq!(foo.pop().unwrap(), "Bar");
        assert_eq!(foo.pop().unwrap(), "Foo");
    }
}
