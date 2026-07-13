struct Rectangle {
    width: i32,
    height: i32,
}

impl Rectangle {
    // 이 함수는 변경하지 마세요.
    fn new(width: i32, height: i32) -> Self {
        if width <= 0 || height <= 0 {
            // 여기서는 `Result`를 반환하는 편이 낫지만, 패닉을 일으킬 수 있는
            // 함수를 테스트하는 방법을 배우려고 합니다.
            panic!("직사각형의 너비와 높이는 양수여야 합니다");
        }

        Rectangle { width, height }
    }
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_width_and_height() {
        // TODO: 생성자에 전달한 크기를 직사각형이 갖는지 검사하세요.
        let rect = Rectangle::new(10, 20);
        assert_eq!(todo!(), 10); // 너비 검사
        assert_eq!(todo!(), 20); // 높이 검사
    }

    // TODO: 너비가 음수인 직사각형을 만들 때 프로그램이 패닉을 일으키는지 검사하세요.
    #[test]
    fn negative_width() {
        let _rect = Rectangle::new(-10, 10);
    }

    // TODO: 높이가 음수인 직사각형을 만들 때 프로그램이 패닉을 일으키는지 검사하세요.
    #[test]
    fn negative_height() {
        let _rect = Rectangle::new(10, -10);
    }
}
