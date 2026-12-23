fn main() {
    let mut data = vec![];
    jpeg_encoder::Encoder::new(&mut data, 90)
        .encode(&[20, 190, 165], 1, 1, jpeg_encoder::ColorType::Rgb)
        .unwrap();
    std::fs::write(std::env::args().nth(1).unwrap(), data).unwrap();
}
