fn main() {
    let mut pair =
        sealed_api::OrderedPair::new(sealed_api::Small::reduced(7), sealed_api::Small::reduced(8))
            .unwrap();
    pair.low = sealed_api::Small::reduced(99);
}
