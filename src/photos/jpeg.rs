use laravel::task;
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::options::DecoderOptions;

/// The page makes pictures at most this many pixels wide and high.
pub const LONGEST_SIDE: usize = 1600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flaw {
    NotAPicture,
    /// Anything that isn't needed to draw it, such as the place it was taken.
    HiddenData,
}

/// Refuses anything but a whole JPEG with nothing in it besides the picture.
pub async fn check(file: Vec<u8>) -> laravel::Result<Result<(), Flaw>> {
    // Drawing it takes a while, and other requests shouldn't wait for that.
    task::spawn_blocking(move || check_parts(&file).and_then(|()| draw(&file)))
        .await
        .map_err(Into::into)
}

fn draw(file: &[u8]) -> Result<(), Flaw> {
    let options = DecoderOptions::default()
        .set_strict_mode(true)
        .set_max_width(LONGEST_SIDE)
        .set_max_height(LONGEST_SIDE);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(file), options);
    decoder.decode().map(|_| ()).map_err(|_| Flaw::NotAPicture)
}

/// A JPEG is a row of parts that start with FF and a number for their kind. This allows only the kinds that draw the
/// picture, so hidden data of a kind nobody thought of is refused as well.
fn check_parts(file: &[u8]) -> Result<(), Flaw> {
    let mut rest = file.strip_prefix(&[0xFF, 0xD8]).ok_or(Flaw::NotAPicture)?;
    loop {
        let [0xFF, kind, after @ ..] = rest else {
            return Err(Flaw::NotAPicture);
        };
        if *kind == 0xD9 {
            // The end. Some phones put a second picture or a video after it.
            return if after.is_empty() {
                Ok(())
            } else {
                Err(Flaw::HiddenData)
            };
        }

        let (part, next) = split_part(after).ok_or(Flaw::NotAPicture)?;
        rest = match kind {
            // Sizes and tables.
            0xC0..=0xC2 | 0xC4 | 0xDB | 0xDD => next,
            0xDA => after_pixels(next).ok_or(Flaw::NotAPicture)?,
            0xE0 if is_plain_header(part) => next,
            // Other headers (Exif is E1) and comments.
            0xE0..=0xEF | 0xFE => return Err(Flaw::HiddenData),
            _ => return Err(Flaw::NotAPicture),
        };
    }
}

/// Every part starts with its length, which counts its own two bytes.
fn split_part(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let length = usize::from(u16::from_be_bytes(*bytes.first_chunk()?));
    let (part, rest) = bytes.split_at_checked(length)?;
    Some((part.get(2..)?, rest))
}

/// "JFIF", a version, the pixel shape, and a small second picture of 0 by 0.
fn is_plain_header(part: &[u8]) -> bool {
    part.len() == 14 && part.starts_with(b"JFIF\0") && part.ends_with(&[0, 0])
}

/// The pixels have no length. They go on until an FF that isn't followed by 00 or a restart number.
fn after_pixels(bytes: &[u8]) -> Option<&[u8]> {
    let end = bytes
        .windows(2)
        .position(|pair| pair[0] == 0xFF && !matches!(pair[1], 0x00 | 0xD0..=0xD7))?;
    bytes.get(end..)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PICTURE: &[u8] = include_bytes!("../../tests/fixtures/photos/bottle.jpg");

    fn flaw(file: &[u8]) -> Option<Flaw> {
        check_parts(file).and_then(|()| draw(file)).err()
    }

    /// The picture with an extra part right after its start.
    fn with_part(kind: u8, content: &[u8]) -> Vec<u8> {
        let length = u16::try_from(content.len() + 2).unwrap_or(u16::MAX).to_be_bytes();
        [&PICTURE[..2], &[0xFF, kind], &length, content, &PICTURE[2..]].concat()
    }

    #[test]
    fn a_plain_picture_is_fine() {
        assert_eq!(flaw(PICTURE), None);
    }

    #[test]
    fn hidden_data_is_refused_wherever_it_is() {
        for kind in (0xE1..=0xEF).chain([0xFE]) {
            assert_eq!(
                flaw(&with_part(kind, b"38.0406,-84.5037")),
                Some(Flaw::HiddenData),
                "{kind:x}"
            );
        }
        // A header that isn't the plain one, and one that comes with a small second picture.
        assert_eq!(flaw(&with_part(0xE0, b"JFXX\0\x10")), Some(Flaw::HiddenData));
        let with_small_picture = b"JFIF\0\x01\x01\0\0\x01\0\x01\x01\x01\0\0\0";
        assert_eq!(flaw(&with_part(0xE0, with_small_picture)), Some(Flaw::HiddenData));
        assert_eq!(flaw(&[PICTURE, b"38.0406"].concat()), Some(Flaw::HiddenData));
        assert_eq!(flaw(&[PICTURE, PICTURE].concat()), Some(Flaw::HiddenData));
    }

    #[test]
    fn anything_but_a_whole_picture_is_refused() {
        let half = &PICTURE[..PICTURE.len() / 2];
        let only_the_ends = [0xFF, 0xD8, 0xFF, 0xD9];
        let png = b"\x89PNG\r\n\x1a\n and more";
        let files: [&[u8]; 7] = [b"", b"\xFF\xD8", b"\xFF\xD8\xFF", png, b"<svg/>", half, &only_the_ends];
        for file in files {
            assert_eq!(flaw(file), Some(Flaw::NotAPicture), "{:?}", &file[..file.len().min(8)]);
        }
        // Starts and ends like a picture, with nonsense for pixels.
        assert_eq!(
            flaw(b"\xFF\xD8\xFF\xDA\0\x02not a picture\xFF\xD9"),
            Some(Flaw::NotAPicture)
        );
        assert_eq!(flaw(&with_part(0xC3, b"??")), Some(Flaw::NotAPicture));
    }

    #[test]
    fn a_picture_larger_than_the_page_makes_is_refused() {
        // Its height and width are in the part that starts with FF C0.
        let sizes = PICTURE
            .windows(2)
            .position(|pair| pair == [0xFF, 0xC0])
            .unwrap_or_default();
        for side in [5, 7] {
            let mut huge = PICTURE.to_vec();
            huge[sizes + side..sizes + side + 2].copy_from_slice(&60_000_u16.to_be_bytes());
            assert_eq!(flaw(&huge), Some(Flaw::NotAPicture));
        }
    }
}
