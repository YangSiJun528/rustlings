# 벡터

벡터는 Rust에서 가장 많이 쓰이는 데이터 구조 가운데 하나입니다. 다른 프로그래밍
언어에서는 단순히 배열이라고 부르기도 하지만, Rust는 조금 더 저수준에서 동작합니다.
Rust의 배열은 스택에 저장되므로 크기를 늘리거나 줄일 수 없고 컴파일 타임에 크기를
알아야 합니다. 벡터는 이러한 제약이 없는 힙에 저장됩니다.

벡터는 책의 뒤쪽 장에서 다루지만 충분히 유용하므로 여기서 조금 일찍 소개합니다.
또 다른 유용한 데이터 구조인 해시 맵은 나중에 살펴봅니다.

## 더 알아보기

- [벡터에 여러 값의 목록 저장하기](https://doc.rust-kr.org/ch08-01-vectors.html)
- [`iter_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.iter_mut)
- [`map`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.map)
