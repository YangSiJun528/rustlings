#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let optional_point = Some(Point { x: 100, y: 200 });

    // TODO: 이 match 구문에 무언가를 추가하여 컴파일러 에러를 고치세요.
    match optional_point {
        Some(p) => println!("좌표는 {},{}입니다", p.x, p.y),
        _ => panic!("일치하는 항목이 없습니다!"),
    }

    println!("{optional_point:?}"); // 이 줄은 변경하지 마세요.
}
