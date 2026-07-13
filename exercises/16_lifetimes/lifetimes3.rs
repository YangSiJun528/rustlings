// 구조체가 참조자를 가질 때도 라이프타임이 필요합니다.

// TODO: 구조체와 관련된 컴파일러 에러를 고치세요.
struct Book {
    author: &str,
    title: &str,
}

fn main() {
    let book = Book {
        author: "George Orwell",
        title: "1984",
    };

    println!("{} by {}", book.title, book.author);
}
