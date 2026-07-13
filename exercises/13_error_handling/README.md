# 에러 처리

대부분의 에러는 프로그램을 완전히 멈춰야 할 만큼 심각하지 않습니다.
함수가 실패한 이유를 쉽게 해석하고 대응할 수 있을 때도 있습니다.
예를 들어 파일을 열려다가 파일이 없어서 실패했다면 프로세스를 종료하는 대신 파일을
새로 만들 수 있습니다.

## 더 알아보기

- [`Result`로 복구 가능한 에러 처리하기](https://doc.rust-kr.org/ch09-02-recoverable-errors-with-result.html)
- [제네릭 데이터 타입](https://doc.rust-kr.org/ch10-01-syntax.html)
- [Result](https://doc.rust-lang.org/rust-by-example/error/result.html)
- [에러 박싱하기](https://doc.rust-lang.org/rust-by-example/error/multiple_error_types/boxing_errors.html)
