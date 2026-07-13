fn main() {
    let mut res = 42;
    let option = Some(12);
    // TODO: Clippy 린트를 고치세요.
    for x in option {
        res += x;
    }

    println!("{res}");
}
