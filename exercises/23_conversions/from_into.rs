// `From` 트레이트는 값에서 값으로 변환할 때 사용합니다. `From`을 구현하면
// `Into` 구현이 자동으로 제공됩니다. 자세한 내용은 다음 문서를 참고하세요.
// https://doc.rust-lang.org/std/convert/trait.From.html

#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
}

// 주어진 문자열을 `Person` 객체로 변환할 수 없을 때 대체 값으로 사용하도록
// Default 트레이트를 구현합니다.
impl Default for Person {
    fn default() -> Self {
        Self {
            name: String::from("John"),
            age: 30,
        }
    }
}

// TODO: "Mark,20" 형식의 문자열에서 `Person`을 파싱할 수 있도록 이 `From`
// 구현을 완성하세요. `"4".parse::<u8>()` 같은 코드로 나이 부분을 `u8`로
// 파싱해야 합니다.
//
// 단계:
// 1. 주어진 문자열을 쉼표로 나누세요.
// 2. 나눈 결과가 2개보다 적거나 많으면 `Person`의 기본값을 반환하세요.
// 3. 나눈 결과의 첫 번째 원소를 이름으로 사용하세요.
// 4. 이름이 비어 있으면 `Person`의 기본값을 반환하세요.
// 5. 두 번째 원소를 나이인 `u8`로 파싱하세요.
// 6. 나이 파싱에 실패하면 `Person`의 기본값을 반환하세요.
impl From<&str> for Person {
    fn from(s: &str) -> Self {}
}

fn main() {
    // `from` 함수를 사용합니다.
    let p1 = Person::from("Mark,20");
    println!("{p1:?}");

    // Person에 `From`이 구현되어 있으므로 `Into`를 사용할 수 있습니다.
    let p2: Person = "Gerald,70".into();
    println!("{p2:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default() {
        let dp = Person::default();
        assert_eq!(dp.name, "John");
        assert_eq!(dp.age, 30);
    }

    #[test]
    fn test_bad_convert() {
        let p = Person::from("");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_good_convert() {
        let p = Person::from("Mark,20");
        assert_eq!(p.name, "Mark");
        assert_eq!(p.age, 20);
    }

    #[test]
    fn test_bad_age() {
        let p = Person::from("Mark,twenty");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_comma_and_age() {
        let p: Person = Person::from("Mark");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_age() {
        let p: Person = Person::from("Mark,");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_name() {
        let p: Person = Person::from(",1");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_name_and_age() {
        let p: Person = Person::from(",");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_name_and_invalid_age() {
        let p: Person = Person::from(",one");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_trailing_comma() {
        let p: Person = Person::from("Mike,32,");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_trailing_comma_and_some_string() {
        let p: Person = Person::from("Mike,32,dog");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }
}
