// 이전 연습문제에 이어 모든 스레드가 작업을 완료하게 하려고 합니다. 이번에는 생성된
// 스레드가 공유 값 `JobStatus.jobs_done`을 업데이트해야 합니다.

use std::{sync::Arc, thread, time::Duration};

struct JobStatus {
    jobs_done: u32,
}

fn main() {
    // TODO: **가변** 공유 상태가 필요하다면 `Arc`만으로는 충분하지 않습니다.
    let status = Arc::new(JobStatus { jobs_done: 0 });

    let mut handles = Vec::new();
    for _ in 0..10 {
        let status_shared = Arc::clone(&status);
        let handle = thread::spawn(move || {
            thread::sleep(Duration::from_millis(250));

            // TODO: 공유 값을 업데이트하기 전에 필요한 동작을 수행해야 합니다.
            status_shared.jobs_done += 1;
        });
        handles.push(handle);
    }

    // 모든 작업이 완료될 때까지 기다립니다.
    for handle in handles {
        handle.join().unwrap();
    }

    // TODO: `JobStatus.jobs_done`의 값을 출력하세요.
    println!("완료한 작업: {}", todo!());
}
