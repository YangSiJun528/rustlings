fn array_and_vec() -> ([i32; 4], Vec<i32>) {
    let a = [10, 20, 30, 40]; // 배열

    // TODO: 배열 `a`와 정확히 같은 원소를 갖는 `v` 벡터를 만드세요.
    // 벡터 매크로를 사용하세요.
    // let v = ???;

    (a, v)
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array_and_vec_similarity() {
        let (a, v) = array_and_vec();
        assert_eq!(a, *v);
    }
}
