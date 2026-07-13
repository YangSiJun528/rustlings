// Rust에서는 `as` 연산자로 타입 캐스팅을 합니다. `as` 연산자는 타입 캐스팅에만
// 쓰이지 않으며 가져온 항목의 이름을 바꿀 때도 사용합니다.

fn average(values: &[f64]) -> f64 {
    let total = values.iter().sum::<f64>();
    // TODO: 나누기 전에 변환하세요.
    total / values.len()
}

fn main() {
    let values = [3.5, 0.3, 13.0, 11.7];
    println!("{}", average(&values));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_proper_type_and_value() {
        assert_eq!(average(&[3.5, 0.3, 13.0, 11.7]), 7.125);
    }
}
