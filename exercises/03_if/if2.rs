// TODO: 이 함수의 컴파일러 에러를 고치세요.
fn picky_eater(food: &str) -> &str {
    if food == "strawberry" {
        "Yummy!"
    } else {
        1
    }
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

// TODO: 테스트를 읽고 원하는 동작을 파악하세요.
// 테스트는 변경하지 말고 모두 통과시키세요.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yummy_food() {
        // `picky_eater`를 인수 "strawberry"로 호출하면 "Yummy!"를 반환해야 한다는 뜻입니다.
        assert_eq!(picky_eater("strawberry"), "Yummy!");
    }

    #[test]
    fn neutral_food() {
        assert_eq!(picky_eater("potato"), "I guess I can eat that.");
    }

    #[test]
    fn default_disliked_food() {
        assert_eq!(picky_eater("broccoli"), "No thanks!");
        assert_eq!(picky_eater("gummy bears"), "No thanks!");
        assert_eq!(picky_eater("literally anything"), "No thanks!");
    }
}
