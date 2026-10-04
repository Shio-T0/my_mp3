mod desktop_helper;
mod mp3;

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn play_mp3() {
        let mp3 = mp3::Mp3::new(f, output);
        mp3.play_bytes();
    }
}
