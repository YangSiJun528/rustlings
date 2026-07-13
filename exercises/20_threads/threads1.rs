// 이 프로그램은 각각 250ms 이상 동작하는 스레드를 여러 개 생성하고, 각 스레드는
// 완료하는 데 걸린 시간을 반환합니다. 프로그램은 생성한 모든 스레드가 끝날 때까지
// 기다린 뒤 반환 값을 벡터에 수집해야 합니다.

use std::{
    thread,
    time::{Duration, Instant},
};

fn main() {
    let mut handles = Vec::new();
    for i in 0..10 {
        let handle = thread::spawn(move || {
            let start = Instant::now();
            thread::sleep(Duration::from_millis(250));
            println!("스레드 {i} 완료");
            start.elapsed().as_millis()
        });
        handles.push(handle);
    }

    let mut results = Vec::new();
    for handle in handles {
        // TODO: 모든 스레드의 결과를 `results` 벡터에 수집하세요.
        // `thread::spawn`이 반환하는 `JoinHandle` 구조체를 사용하세요.
    }

    if results.len() != 10 {
        panic!("아직 완료되지 않은 스레드가 있습니다!");
    }

    println!();
    for (i, result) in results.into_iter().enumerate() {
        println!("스레드 {i}에 {result}ms가 걸렸습니다");
    }
}
