fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    // TODO: 테스트의 줄 순서만 바꾸어 컴파일러 에러를 고치세요.
    // 줄을 추가하거나 변경하거나 제거하지 마세요.
    #[test]
    fn move_semantics4() {
        let mut x = Vec::new();
        let y = &mut x;
        let z = &mut x;
        y.push(42);
        z.push(13);
        assert_eq!(x, [42, 13]);
    }
}
