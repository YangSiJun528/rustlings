// 이 연습문제는 `errors4`를 수정한 버전입니다. `Box`와 `From` 트레이트처럼
// 과정의 뒤쪽에서 배울 개념을 사용합니다. 지금 자세히 이해할 필요는 없지만 원한다면
// 미리 읽어도 됩니다. 지금은 `Box<dyn ???>` 타입을 "???를 하는 것이면 무엇이든
// 원한다"라는 타입으로 생각하세요.
//
// 간단히 말해 이 박스 사용법은 값을 소유하면서 그 값이 특정 트레이트를 구현한
// 타입인지에만 관심이 있을 때 씁니다. `Box`를 `Box<dyn Trait>` 타입으로 선언하면
// 컴파일러는 해당 문맥에서 쓰는 모든 값이 `Trait`를 구현했는지 확인합니다. 이
// 연습문제의 문맥은 `Result`로 반환할 수 있는 여러 에러입니다.

use std::error::Error;
use std::fmt;

#[derive(PartialEq, Debug)]
enum CreationError {
    Negative,
    Zero,
}

// `CreationError`가 `Error`를 구현하려면 필요합니다.
impl fmt::Display for CreationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let description = match *self {
            CreationError::Negative => "음수입니다",
            CreationError::Zero => "0입니다",
        };
        f.write_str(description)
    }
}

impl Error for CreationError {}

#[derive(PartialEq, Debug)]
struct PositiveNonzeroInteger(u64);

impl PositiveNonzeroInteger {
    fn new(value: i64) -> Result<PositiveNonzeroInteger, CreationError> {
        match value {
            x if x < 0 => Err(CreationError::Negative),
            0 => Err(CreationError::Zero),
            x => Ok(PositiveNonzeroInteger(x as u64)),
        }
    }
}

// TODO: 올바른 반환 타입 `Result<(), Box<dyn ???>>`을 추가하세요. 두 에러를 모두
// 설명하는 데 무엇을 쓸 수 있을까요? 두 에러가 모두 구현한 트레이트가 있을까요?
fn main() {
    let pretend_user_input = "42";
    let x: i64 = pretend_user_input.parse()?;
    println!("출력={:?}", PositiveNonzeroInteger::new(x)?);
    Ok(())
}
