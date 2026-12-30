//! Writes pictures as PNG files, and those as text.

use miniz_oxide::deflate::compress_to_vec_zlib;

use crate::Picture;

/// The bytes of a PNG file. What is see-through is not kept.
pub(super) fn png(picture: &Picture) -> Vec<u8> {
    let row = picture.width as usize * 4;
    let mut lines = Vec::with_capacity(picture.rgba.len());
    let mut above = vec![0; row];
    for line in picture.rgba.chunks_exact(row.max(4)) {
        // Each line only tells how it differs from the one above, which is little in an interface.
        lines.push(2);
        let pixels = line.as_chunks::<4>().0.iter().zip(above.as_chunks::<4>().0);
        lines.extend(pixels.flat_map(|(p, a)| [0, 1, 2].map(|i| p[i].wrapping_sub(a[i]))));
        above.copy_from_slice(line);
    }
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = Vec::new();
    head.extend(picture.width.to_be_bytes());
    head.extend(picture.height.to_be_bytes());
    // 8 bit for each of red, green and blue.
    head.extend([8, 2, 0, 0, 0]);
    chunk(&mut file, b"IHDR", &head);
    chunk(&mut file, b"IDAT", &compress_to_vec_zlib(&lines, 6));
    chunk(&mut file, b"IEND", &[]);
    file
}

fn chunk(file: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    // No picture of a window comes near the four gigabytes that fit.
    file.extend((data.len() as u32).to_be_bytes());
    let from = file.len();
    file.extend(kind);
    file.extend(data);
    let sum = crc(&file[from..]);
    file.extend(sum.to_be_bytes());
}

fn crc(bytes: &[u8]) -> u32 {
    let sum = bytes.iter().fold(u32::MAX, |sum, b| {
        (0..8).fold(sum ^ u32::from(*b), |s, _| (s >> 1) ^ (0xEDB8_8320 & (s & 1).wrapping_neg()))
    });
    !sum
}

/// Bytes as text.
pub(super) fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let all =
            three.iter().fold(0, |all, b| all << 8 | u32::from(*b)) << (8 * (3 - three.len()));
        for i in 0..4 {
            let sign = SIGNS[(all >> (18 - 6 * i)) as usize & 63];
            out.push(if i <= three.len() { char::from(sign) } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use miniz_oxide::inflate::decompress_to_vec_zlib;

    use super::*;

    #[test]
    fn a_picture_is_a_file_with_all_its_pixels() {
        let rgba = vec![1, 2, 3, 255, 4, 5, 6, 255, 1, 2, 4, 255, 0, 5, 6, 255];
        let file = png(&Picture { width: 2, height: 2, rgba });
        assert!(
            file.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x02\0\0\0\x02\x08\x02\0\0\0")
        );
        let end = [b"\0\0\0\0IEND".as_slice(), &0xAE42_6082_u32.to_be_bytes()].concat();
        assert!(file.ends_with(&end), "the sum that every PNG file ends with");
        let data = file.windows(4).position(|w| w == b"IDAT").expect("it has pixels") + 4;
        let lines = decompress_to_vec_zlib(&file[data..]).expect("they are packed");
        assert_eq!(lines, [2, 1, 2, 3, 4, 5, 6, 2, 0, 0, 1, 252, 0, 0]);
    }

    #[test]
    fn bytes_become_text() {
        let known =
            [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg==")];
        for (bytes, text) in known {
            assert_eq!(base64(bytes.as_bytes()), text);
        }
        assert_eq!(base64(&[0xFB, 0xFF]), "+/8=");
    }
}
