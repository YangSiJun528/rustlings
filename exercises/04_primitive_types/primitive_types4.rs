fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    #[test]
    fn slice_out_of_array() {
        let a = [1, 2, 3, 4, 5];

        // TODO: 테스트가 통과하도록 배열 `a`에서 `nice_slice`라는 슬라이스를 얻으세요.
        // let nice_slice = ???

        assert_eq!([2, 3, 4], nice_slice);
    }
}
