// AsRef와 AsMut을 사용하면 참조자 사이를 저렴하게 변환할 수 있습니다. 자세한 내용은
// 각각 https://doc.rust-lang.org/std/convert/trait.AsRef.html 과
// https://doc.rust-lang.org/std/convert/trait.AsMut.html 을 참고하세요.

// 주어진 인수의 문자 수가 아닌 바이트 수를 구합니다.
// (`.len()`은 문자열의 바이트 수를 반환합니다.)
// TODO: `AsRef` 트레이트를 트레이트 바운드로 적절히 추가하세요.
fn byte_counter<T>(arg: T) -> usize {
    arg.as_ref().len()
}

// 주어진 인수의 바이트 수가 아닌 문자 수를 구합니다.
// TODO: `AsRef` 트레이트를 트레이트 바운드로 적절히 추가하세요.
fn char_counter<T>(arg: T) -> usize {
    arg.as_ref().chars().count()
}

// `as_mut()`을 사용하여 수를 제곱합니다.
// TODO: 적절한 트레이트 바운드를 추가하세요.
fn num_sq<T>(arg: &mut T) {
    // TODO: 함수 본문을 구현하세요.
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn different_counts() {
        let s = "Café au lait";
        assert_ne!(char_counter(s), byte_counter(s));
    }

    #[test]
    fn same_counts() {
        let s = "Cafe au lait";
        assert_eq!(char_counter(s), byte_counter(s));
    }

    #[test]
    fn different_counts_using_string() {
        let s = String::from("Café au lait");
        assert_ne!(char_counter(s.clone()), byte_counter(s));
    }

    #[test]
    fn same_counts_using_string() {
        let s = String::from("Cafe au lait");
        assert_eq!(char_counter(s.clone()), byte_counter(s));
    }

    #[test]
    fn mut_box() {
        let mut num: Box<u32> = Box::new(3);
        num_sq(&mut num);
        assert_eq!(*num, 9);
    }
}
