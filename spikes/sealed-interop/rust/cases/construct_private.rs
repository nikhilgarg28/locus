fn main() {
    let _ = sealed_api::Small {
        value: 500,
        _bounded: panic!(),
    };
}
