# 라이프타임

라이프타임은 주어진 상황에서 참조자가 유효할 만큼 오래 사는지 검사하는 방법을
컴파일러에 알려 줍니다. 예를 들어 "반환 값이 유효하도록 매개변수 'a'가 매개변수
'b'만큼 오래 사는지 확인하라"고 나타냅니다.

라이프타임은 대여, 즉 참조자에만 필요합니다. 복사되거나 이동된 매개변수는 해당
스코프에서 소유되며 바깥에서 참조할 수 없기 때문입니다. 라이프타임을 사용하면 함수
같은 코드를 호출할 때 인수가 유효한지 검사할 수 있습니다. 라이프타임은 호출자에게
제약을 줍니다.

라이프타임 명시를 더 배우고 싶다면 [lifetimekata](https://tfpk.github.io/lifetimekata/)
프로젝트를 살펴보세요. Rustlings와 비슷한 형식으로 라이프타임 명시 작성만을 다룹니다.

## 더 알아보기

- [라이프타임(Rust By Example)](https://doc.rust-lang.org/stable/rust-by-example/scope/lifetime.html)
- [라이프타임으로 참조자의 유효성 검증하기](https://doc.rust-kr.org/ch10-03-lifetime-syntax.html)
