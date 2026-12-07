//! Hash values must stay stable across perceptual-hash library updates:
//! duplicate detection thresholds are tuned against them.

use figif_core::hashers::{BlockHasher, DHasher, ImageHash, PHasher};
use figif_core::traits::FrameHasher;
use image::{Rgba, RgbaImage};

/// A deterministic frame of pseudo-random 8x6 blocks, so every hash
/// algorithm sees structure in both directions.
fn frame(seed: u32) -> RgbaImage {
    RgbaImage::from_fn(64, 48, |x, y| {
        let (bx, by) = (x / 8, y / 6);
        let v = ((bx * (37 + seed * 22) + by * 91 + bx * by * seed * 7) % 256) as u8;
        Rgba([v, v / 2 + x as u8, 255 - v, 255])
    })
}

fn hashes<H: FrameHasher<Hash = ImageHash>>(hasher: &H) -> Vec<Vec<u8>> {
    (0..3)
        .map(|seed| hasher.hash_frame(&frame(seed)).as_bytes().to_vec())
        .collect()
}

#[test]
fn dhash_values_are_stable() {
    // image_hasher resizes with image 0.25 (img_hash used image 0.23); one
    // bit of the second frame's dHash moved (0xd3 -> 0xc3) with it.
    assert_eq!(
        hashes(&DHasher::new()),
        [
            [0x3f, 0xcf, 0xf9, 0x3f, 0xe7, 0xf9, 0x9f, 0xe7],
            [0xcf, 0x73, 0xc9, 0x73, 0xcd, 0x66, 0xc3, 0xa5],
            [0x67, 0xcd, 0xa6, 0x5d, 0x59, 0xb2, 0x9b, 0x36],
        ]
    );
}

#[test]
fn phash_values_are_stable() {
    // The median DCT hash. Until 0.2 PHasher computed a 40-bit double
    // gradient hash instead, so 0.1 pHash values are not comparable.
    assert_eq!(
        hashes(&PHasher::new()),
        [
            [0x21, 0xb8, 0xf2, 0xf8, 0xe0, 0xe8, 0x2d, 0x76],
            [0x85, 0xa8, 0x52, 0xf1, 0x58, 0xf0, 0x3f, 0x97],
            [0xc1, 0x39, 0x61, 0xc6, 0xa8, 0x78, 0x73, 0xee],
        ]
    );
}

#[test]
fn blockhash_values_are_stable() {
    assert_eq!(
        hashes(&BlockHasher::new()),
        [
            [0x70, 0x9c, 0xe3, 0x70, 0x8c, 0xe3, 0x38, 0xcc],
            [0xd8, 0x64, 0xda, 0x64, 0xd2, 0x68, 0xd4, 0xaa],
            [0x6c, 0xd2, 0xa8, 0xf0, 0x52, 0xa5, 0x92, 0xec],
        ]
    );
}

/// Thresholds scale with `hash_bits()`, so every hash must carry exactly
/// one bit per cell of its configured size.
#[test]
fn hashes_have_one_bit_per_cell() {
    fn bits<H: FrameHasher<Hash = ImageHash>>(hasher: &H) -> u32 {
        8 * hasher.hash_frame(&frame(0)).as_bytes().len() as u32
    }
    for size in [8, 16] {
        let d = DHasher::with_size(size, size);
        let p = PHasher::with_size(size, size);
        let b = BlockHasher::with_size(size, size);
        assert_eq!(bits(&d), d.hash_bits(), "dHash {size}x{size}");
        assert_eq!(bits(&p), p.hash_bits(), "pHash {size}x{size}");
        assert_eq!(bits(&b), b.hash_bits(), "blockhash {size}x{size}");
    }
}

#[test]
fn distances_are_stable() {
    let hasher = DHasher::new();
    let a = hasher.hash_frame(&frame(0));
    let b = hasher.hash_frame(&frame(1));
    assert_eq!(hasher.distance(&a, &a), 0);
    assert_eq!(hasher.distance(&a, &b), 29);
}
