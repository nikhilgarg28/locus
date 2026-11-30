fn main() {
    let c = std::cell::Cell::new(sealed_api::OwnedSmall::reduced(7));
    let _ = native_client::cell_read(&c);
}
