// 이전 `from_into` 연습문제와 비슷하지만 이번에는 `FromStr`을 구현하고 기본값으로
// 대체하는 대신 에러를 반환합니다. 또한 `FromStr`을 구현하면 문자열의 `parse`
// 메서드로 구현체 타입의 객체를 만들 수 있습니다. 자세한 내용은 다음 문서를 참고하세요.
// https://doc.rust-lang.org/std/str/trait.FromStr.html

use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Person {
    name: String,
    age: u8,
}

// `FromStr` 구현에 사용할 에러 타입입니다.
#[derive(Debug, PartialEq)]
enum ParsePersonError {
    // 잘못된 필드 개수
    BadLen,
    // 빈 이름 필드
    NoName,
    // parse::<u8>()에서 나온 에러를 감싼 값
    ParseInt(ParseIntError),
}

// TODO: "Mark,20" 형식의 문자열에서 `Person`을 파싱할 수 있도록 이 `FromStr`
// 구현을 완성하세요. `"4".parse::<u8>()` 같은 코드로 나이 부분을 `u8`로
// 파싱해야 합니다.
//
// 단계:
// 1. 주어진 문자열을 쉼표로 나누세요.
// 2. 나눈 결과가 2개보다 적거나 많으면 `ParsePersonError::BadLen` 에러를 반환하세요.
// 3. 나눈 결과의 첫 번째 원소를 이름으로 사용하세요.
// 4. 이름이 비어 있으면 `ParsePersonError::NoName` 에러를 반환하세요.
// 5. 두 번째 원소를 나이인 `u8`로 파싱하세요.
// 6. 나이 파싱에 실패하면 `ParsePersonError::ParseInt` 에러를 반환하세요.
impl FromStr for Person {
    type Err = ParsePersonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {}
}

fn main() {
    let p = "Mark,20".parse::<Person>();
    println!("{p:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use ParsePersonError::*;

    #[test]
    fn empty_input() {
        assert_eq!("".parse::<Person>(), Err(BadLen));
    }

    #[test]
    fn good_input() {
        let p = "John,32".parse::<Person>();
        assert!(p.is_ok());
        let p = p.unwrap();
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 32);
    }

    #[test]
    fn missing_age() {
        assert!(matches!("John,".parse::<Person>(), Err(ParseInt(_))));
    }

    #[test]
    fn invalid_age() {
        assert!(matches!("John,twenty".parse::<Person>(), Err(ParseInt(_))));
    }

    #[test]
    fn missing_comma_and_age() {
        assert_eq!("John".parse::<Person>(), Err(BadLen));
    }

    #[test]
    fn missing_name() {
        assert_eq!(",1".parse::<Person>(), Err(NoName));
    }

    #[test]
    fn missing_name_and_age() {
        assert!(matches!(",".parse::<Person>(), Err(NoName | ParseInt(_))));
    }

    #[test]
    fn missing_name_and_invalid_age() {
        assert!(matches!(
            ",one".parse::<Person>(),
            Err(NoName | ParseInt(_)),
        ));
    }

    #[test]
    fn trailing_comma() {
        assert_eq!("John,32,".parse::<Person>(), Err(BadLen));
    }

    #[test]
    fn trailing_comma_and_some_string() {
        assert_eq!("John,32,man".parse::<Person>(), Err(BadLen));
    }
}
