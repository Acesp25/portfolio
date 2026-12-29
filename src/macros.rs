macro_rules! relative {
    ($path:expr) => {
        concat!(env!("CARGO_MANIFEST_DIR"), $path)
    };
}
