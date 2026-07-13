# 타입 변환

Rust는 주어진 타입의 값을 다른 타입으로 변환하는 여러 방법을 제공합니다.

가장 단순한 타입 변환은 이항 연산자 `as`로 나타내는 타입 캐스트 표현식입니다. 예를 들어
`1`은 정수이고 `1.0`은 부동 소수점 수이므로 `println!("{}", 1 + 1.0);`은
컴파일되지 않습니다. 하지만 `println!("{}", 1 as f32 + 1.0)`은 컴파일됩니다.
[`using_as`](using_as.rs) 연습문제에서 이를 다룹니다.

Rust는 구현하면 타입 변환을 쉽게 해 주는 트레이트도 제공합니다. 이 트레이트는
[`convert`](https://doc.rust-lang.org/std/convert/index.html) 모듈에서 찾을 수 있습니다.
다음 트레이트를 다룹니다.

- [`from_into`](from_into.rs)의 `From`과 `Into`
- [`try_from_into`](try_from_into.rs)의 `TryFrom`과 `TryInto`
- [`as_ref_mut`](as_ref_mut.rs)의 `AsRef`와 `AsMut`

또한 `std::str` 모듈은 문자열의 `parse` 메서드로 문자열을 대상 타입으로 변환하도록
돕는 [`FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html) 트레이트를 제공합니다.
`Person` 타입에 올바르게 구현하면 `let p: Person = "Mark,20".parse().unwrap()`이
컴파일되고 패닉 없이 실행됩니다.

이것이 ***표준 라이브러리 안에서*** 데이터를 원하는 타입으로 변환하는 주요 방법입니다.

## 더 알아보기

책에서 직접 다루지는 않지만 표준 라이브러리에 관련 문서가 잘 갖춰져 있습니다.

- [변환](https://doc.rust-lang.org/std/convert/index.html)
- [`FromStr` 트레이트](https://doc.rust-lang.org/std/str/trait.FromStr.html)
