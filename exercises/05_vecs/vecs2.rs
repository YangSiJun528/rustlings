fn vec_loop(input: &[i32]) -> Vec<i32> {
    let mut output = Vec::new();

    for element in input {
        // TODO: `input` 슬라이스의 각 원소에 2를 곱하여 `output` 벡터에
        // 추가하세요.
    }

    output
}

fn vec_map_example(input: &[i32]) -> Vec<i32> {
    // 매핑한 뒤 벡터로 수집하는 예제입니다.
    // `input` 슬라이스의 각 원소에 1을 더한 값으로 매핑합니다.
    // 입력이 `[1, 2, 3]`이면 출력은 `[2, 3, 4]`입니다.
    input.iter().map(|element| element + 1).collect()
}

fn vec_map(input: &[i32]) -> Vec<i32> {
    // TODO: 여기서도 `input` 슬라이스의 각 원소에 2를 곱합니다. 다만 빈 벡터에
    // 직접 추가하는 대신 반복자로 매핑하세요.
    // 위의 `vec_map_example` 함수에 있는 예제를 참고하세요.
    input
        .iter()
        .map(|element| {
            // ???
        })
        .collect()
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec_loop() {
        let input = [2, 4, 6, 8, 10];
        let ans = vec_loop(&input);
        assert_eq!(ans, [4, 8, 12, 16, 20]);
    }

    #[test]
    fn test_vec_map_example() {
        let input = [1, 2, 3];
        let ans = vec_map_example(&input);
        assert_eq!(ans, [2, 3, 4]);
    }

    #[test]
    fn test_vec_map() {
        let input = [2, 4, 6, 8, 10];
        let ans = vec_map(&input);
        assert_eq!(ans, [4, 8, 12, 16, 20]);
    }
}
