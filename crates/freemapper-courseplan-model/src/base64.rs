// SPDX-License-Identifier: AGPL-3.0-or-later

//! Base64 (RFC 4648, standard alphabet, padded) for the data of an image special object, without a
//! dependency (ADR 0006).

/// The base64 text of `bytes`.
pub fn encode(_bytes: &[u8]) -> String {
    todo!()
}

/// The number of bytes `text` decodes to, or `None` when it is not padded standard base64.
pub fn decode_len_ok(_text: &str) -> Option<usize> {
    todo!()
}

/// The image format (`png`, `jpg`, `gif`, `bmp`) the magic bytes of `bytes` name.
pub fn looks_like_image(_bytes: &[u8]) -> Option<&'static str> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_encode_matches_rfc4648_vectors() {
        for (plain, coded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(encode(plain.as_bytes()), coded, "{plain:?}");
            assert_eq!(decode_len_ok(coded), Some(plain.len()), "{coded:?}");
        }
    }

    #[test]
    fn base64_text_that_is_not_padded_standard_base64_is_refused() {
        for bad in [
            "Zg=",
            "Zg",
            "Zm9v!",
            "Zm9v Zg==",
            "Zg==Zm9v",
            "Z===",
            "Zm-v",
        ] {
            assert_eq!(decode_len_ok(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn base64_png_magic_bytes_detected() {
        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0];
        assert_eq!(looks_like_image(&png), Some("png"));
        assert_eq!(looks_like_image(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
        assert_eq!(looks_like_image(b"GIF89a"), Some("gif"));
        assert_eq!(looks_like_image(b"BM\x00\x00"), Some("bmp"));
        assert_eq!(looks_like_image(b"hello"), None);
        assert_eq!(looks_like_image(&[]), None);
    }
}
