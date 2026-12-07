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
    assert_eq!(
        hashes(&PHasher::new()),
        [
            [0xe3, 0xed, 0x53, 0x8a, 0x10],
            [0xdb, 0xbf, 0xd9, 0x4d, 0x71],
            [0xbb, 0xd7, 0x75, 0x96, 0x4b],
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

#[test]
fn distances_are_stable() {
    let hasher = DHasher::new();
    let a = hasher.hash_frame(&frame(0));
    let b = hasher.hash_frame(&frame(1));
    assert_eq!(hasher.distance(&a, &a), 0);
    assert_eq!(hasher.distance(&a, &b), 29);
}
