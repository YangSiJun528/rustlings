// 문자 (`char`)

fn main() {
    // _작은따옴표_에 주목하세요. 지금까지 보아 온 큰따옴표와 다릅니다.
    let my_first_initial = 'C';
    if my_first_initial.is_alphabetic() {
        println!("알파벳입니다!");
    } else if my_first_initial.is_numeric() {
        println!("숫자입니다!");
    } else {
        println!("알파벳도 숫자도 아닙니다!");
    }

    // TODO: 앞의 예제와 비슷하게, 좋아하는 문자를 값으로 갖는 `your_character`
    // 변수를 아래에 선언하세요.
    // 글자, 작은따옴표로 감싼 숫자, 특수 문자, 모국어와 다른 언어의 문자,
    // 이모지 등을 시도해 보세요 😉
    // let your_character = '';

    if your_character.is_alphabetic() {
        println!("알파벳입니다!");
    } else if your_character.is_numeric() {
        println!("숫자입니다!");
    } else {
        println!("알파벳도 숫자도 아닙니다!");
    }
}
