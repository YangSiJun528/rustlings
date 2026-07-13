// 이 연습문제에서는 `Rc<T>` 타입으로 소유자가 여러 명인 개념을 표현합니다. 태양계를
// 본뜬 모델로 `Sun` 타입 하나와 여러 `Planet`이 있습니다. 행성은 태양의 소유권을
// 가져 태양 주위를 돈다는 것을 나타냅니다.

use std::rc::Rc;

#[derive(Debug)]
struct Sun;

#[derive(Debug)]
enum Planet {
    Mercury(Rc<Sun>),
    Venus(Rc<Sun>),
    Earth(Rc<Sun>),
    Mars(Rc<Sun>),
    Jupiter(Rc<Sun>),
    Saturn(Rc<Sun>),
    Uranus(Rc<Sun>),
    Neptune(Rc<Sun>),
}

impl Planet {
    fn details(&self) {
        println!("{self:?}에서 인사합니다!");
    }
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc1() {
        let sun = Rc::new(Sun);
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 1개

        let mercury = Planet::Mercury(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 2개
        mercury.details();

        let venus = Planet::Venus(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 3개
        venus.details();

        let earth = Planet::Earth(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 4개
        earth.details();

        let mars = Planet::Mars(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 5개
        mars.details();

        let jupiter = Planet::Jupiter(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 6개
        jupiter.details();

        // TODO
        let saturn = Planet::Saturn(Rc::new(Sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 7개
        saturn.details();

        // TODO
        let uranus = Planet::Uranus(Rc::new(Sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 8개
        uranus.details();

        // TODO
        let neptune = Planet::Neptune(Rc::new(Sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 9개
        neptune.details();

        assert_eq!(Rc::strong_count(&sun), 9);

        drop(neptune);
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 8개

        drop(uranus);
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 7개

        drop(saturn);
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 6개

        drop(jupiter);
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 5개

        drop(mars);
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 4개

        // TODO
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 3개

        // TODO
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 2개

        // TODO
        println!("reference count = {}", Rc::strong_count(&sun)); // 참조자 1개

        assert_eq!(Rc::strong_count(&sun), 1);
    }
}
