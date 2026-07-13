// 이 연습문제에서는 0부터 99까지의 값을 갖는 `numbers`라는 `u32` 벡터가
// 주어집니다. 이 숫자 집합을 서로 다른 스레드 8개에서 동시에 사용하려고 합니다.
// 각 스레드는 오프셋을 두고 여덟 칸마다 있는 값의 합을 구합니다.
//
// 첫 번째 스레드(오프셋 0)는 0, 8, 16, …의 합을 구합니다.
// 두 번째 스레드(오프셋 1)는 1, 9, 17, …의 합을 구합니다.
// 세 번째 스레드(오프셋 2)는 2, 10, 18, …의 합을 구합니다.
// …
// 여덟 번째 스레드(오프셋 7)는 7, 15, 23, …의 합을 구합니다.
//
// 각 스레드는 숫자 벡터를 가리키는 참조 카운트 포인터를 소유해야 합니다.
// 하지만 `Rc`는 스레드 안전하지 않으므로 `Arc`를 사용해야 합니다.
//
// 스레드를 생성하고 합류하는 방법에는 신경 쓰지 마세요. 스레드 연습문제에서
// 나중에 연습합니다.

// 아래 줄은 변경하지 마세요.
#![forbid(unused_imports)]
use std::{sync::Arc, thread};

fn main() {
    let numbers: Vec<_> = (0..100u32).collect();

    // TODO: `Arc`를 사용해 `shared_numbers`를 정의하세요.
    // let shared_numbers = ???;

    let mut join_handles = Vec::new();

    for offset in 0..8 {
        // TODO: `shared_numbers`를 사용해 `child_numbers`를 정의하세요.
        // let child_numbers = ???;

        let handle = thread::spawn(move || {
            let sum: u32 = child_numbers.iter().filter(|&&n| n % 8 == offset).sum();
            println!("오프셋 {offset}의 합은 {sum}입니다");
        });

        join_handles.push(handle);
    }

    for handle in join_handles.into_iter() {
        handle.join().unwrap();
    }
}
