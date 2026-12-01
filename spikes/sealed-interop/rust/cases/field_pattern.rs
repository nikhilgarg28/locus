fn main() {
    let sealed_api::Small { value, .. } = sealed_api::Small::reduced(7);
    let _ = value;
}
