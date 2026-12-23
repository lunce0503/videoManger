pub fn dimensions(bytes: &[u8]) -> Option<(u16, u16)> {
    let mut decoder = jpeg_decoder::Decoder::new(bytes);
    decoder.read_info().ok()?;
    let info = decoder.info()?;
    if info.width > 1920
        || info.height > 1920
        || info.width as usize * info.height as usize > 2073600
    {
        return None;
    }
    decoder.set_max_decoding_buffer_size(8294400);
    decoder.decode().ok()?;
    Some((info.width, info.height))
}
