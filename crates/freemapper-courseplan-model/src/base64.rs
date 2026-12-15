// SPDX-License-Identifier: AGPL-3.0-or-later

//! Base64 (RFC 4648, standard alphabet, padded) for the data of an image special object, without a
//! dependency (ADR 0006).

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The base64 text of `bytes`.
pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The number of bytes `text` decodes to, or `None` when it is not padded standard base64.
pub fn decode_len_ok(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    if bytes.len() & 3 != 0 {
        return None;
    }
    let padding = bytes.iter().rev().take_while(|b| **b == b'=').count();
    if padding > 2 {
        return None;
    }
    let (data, _) = bytes.split_at(bytes.len() - padding);
    if !data.iter().all(|b| ALPHABET.contains(b)) {
        return None;
    }
    Some(bytes.len() / 4 * 3 - padding)
}

/// The bytes of padded standard base64 `text`, or `None` when it is not that.
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let len = decode_len_ok(text)?;
    let mut out = Vec::with_capacity(len);
    for chunk in text.as_bytes().chunks(4) {
        let mut n = 0u32;
        let mut digits = 0_usize;
        for b in chunk.iter().take_while(|b| **b != b'=') {
            let value = ALPHABET.iter().position(|a| a == b)?;
            n = n << 6 | value as u32;
            digits += 1;
        }
        let bytes = if digits == 4 {
            3
        } else {
            digits.checked_sub(1)?
        };
        n <<= 6 * (4 - digits);
        // The spare bits of the last digit are zero in what `encode` writes; anything else is no copy of it.
        if n & ((1 << (24 - 8 * bytes)) - 1) != 0 {
            return None;
        }
        out.extend_from_slice(&n.to_be_bytes()[1..=bytes]);
    }
    Some(out)
}

/// The image format (`png`, `jpg`, `gif`, `bmp`) the magic bytes of `bytes` name.
pub fn looks_like_image(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.starts_with(b"BM") {
        Some("bmp")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_decode_inverts_encode_and_refuses_what_is_not_base64() {
        for plain in [
            &b""[..],
            b"f",
            b"fo",
            b"foo",
            b"foob",
            &[0, 255, 128, 7, 9][..],
        ] {
            assert_eq!(decode(&encode(plain)).as_deref(), Some(plain));
        }
        for bad in ["Zg=", "Zg==Zg==", "Z!==", "Zm9v\n", "Zh=="] {
            assert_eq!(decode(bad), None, "{bad:?}");
        }
    }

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
