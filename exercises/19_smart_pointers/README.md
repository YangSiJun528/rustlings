# 스마트 포인터

Rust에서 스마트 포인터는 메모리 주소를 담아 다른 데이터를 참조하면서 추가 메타데이터와
기능도 갖는 변수입니다. Rust의 스마트 포인터는 가리키는 데이터를 소유하는 경우가 많지만,
참조자는 데이터를 빌리기만 합니다.

## 더 알아보기

- [스마트 포인터](https://doc.rust-kr.org/ch15-00-smart-pointers.html)
- [`Box<T>`를 사용하여 힙에 있는 데이터 가리키기](https://doc.rust-kr.org/ch15-01-box.html)
- [`Rc<T>`, 참조 카운트 스마트 포인터](https://doc.rust-kr.org/ch15-04-rc.html)
- [공유 상태 동시성](https://doc.rust-kr.org/ch16-03-shared-state.html)
- [Cow 문서](https://doc.rust-lang.org/std/borrow/enum.Cow.html)
