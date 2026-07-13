// `Vec<T>`는 타입 `T`에 대한 제네릭입니다. 대부분의 경우 컴파일러는 구체적인 타입의
// 값을 벡터에 추가한 뒤와 같이 `T`를 추론할 수 있습니다. 하지만 이 연습문제에서는
// 타입 명시로 컴파일러를 도와야 합니다.

fn main() {
    // TODO: 벡터의 타입 `Vec<T>`를 명시하여 컴파일러 에러를 고치세요.
    // `u8`과 `i8`에서 만들 수 있는 정수 타입을 `T`로 선택하세요.
    let mut numbers = Vec::new();

    // 아래 줄은 변경하지 마세요.
    let n1: u8 = 42;
    numbers.push(n1.into());
    let n2: i8 = -1;
    numbers.push(n2.into());

    println!("{numbers:?}");
}
