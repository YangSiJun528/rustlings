// `use` 키워드로 어디에 있는 모듈 경로든, 특히 표준 라이브러리의 모듈 경로를
// 현재 스코프로 가져올 수 있습니다.

// TODO: `std::time` 모듈의 `SystemTime`과 `UNIX_EPOCH`를 현재 스코프로 가져오세요.
// 한 줄로 작성하면 더 깔끔합니다!
// use ???;

fn main() {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(n) => println!("1970-01-01 00:00:00 UTC는 {}초 전입니다!", n.as_secs()),
        Err(_) => panic!("SystemTime이 UNIX EPOCH보다 이전입니다!"),
    }
}
