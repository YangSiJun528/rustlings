# Option

`Option` 타입은 있을 수도 있고 없을 수도 있는 값을 나타냅니다. 모든 `Option`은 값을 담은
`Some`이거나 값을 담지 않은 `None`입니다. `Option` 타입은 다음과 같이 용도가 다양하여
Rust 코드에서 매우 흔히 사용됩니다.

- 초깃값
- 전체 입력 범위에 대해 정의되지 않은 함수(부분 함수)의 반환 값
- 단순한 에러를 보고하는 반환 값(에러일 때 `None` 반환)
- 선택적인 구조체 필드
- 빌려주거나 "가져올" 수 있는 구조체 필드
- 선택적인 함수 인수
- 널 가능 포인터
- 다루기 어려운 상황에서 값을 바꿔 꺼내기

## 더 알아보기

- [열거형 정의에서의 제네릭](https://doc.rust-kr.org/ch10-01-syntax.html#열거형-정의에서)
- [Option 모듈 문서](https://doc.rust-lang.org/std/option/)
- [Option 열거형 문서](https://doc.rust-lang.org/std/option/enum.Option.html)
- [if let](https://doc.rust-lang.org/rust-by-example/flow_control/if_let.html)
- [while let](https://doc.rust-lang.org/rust-by-example/flow_control/while_let.html)
