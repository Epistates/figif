//! Perceptual hash (pHash) implementation using DCT.

use crate::traits::FrameHasher;
use image::RgbaImage;
use image_hasher::{HashAlg, HasherConfig, ImageHash};

/// Perceptual hash (pHash) using Discrete Cosine Transform.
///
/// pHash is more robust to image transformations than simpler hashes
/// but is slower to compute. It works by analyzing the frequency
/// components of the image.
///
/// # Algorithm
///
/// 1. Convert to grayscale
/// 2. Resize to twice the hash size (16x16 for the default 8x8 hash)
/// 3. Apply DCT (Discrete Cosine Transform)
/// 4. Keep only low-frequency components (top-left 8x8)
/// 5. Compute median and create hash based on above/below median
///
/// This is the median DCT hash of libpHash, computed by `image_hasher`.
///
/// # Example
///
/// ```ignore
/// use figif_core::hashers::PHasher;
/// use figif_core::traits::FrameHasher;
///
/// let hasher = PHasher::new();
/// let hash = hasher.hash_frame(&image);
/// ```
#[derive(Debug, Clone)]
pub struct PHasher {
    hash_width: u32,
    hash_height: u32,
}

impl Default for PHasher {
    fn default() -> Self {
        Self::new()
    }
}

impl PHasher {
    /// Create a new pHash hasher with default 8x8 hash size.
    pub fn new() -> Self {
        Self::with_size(8, 8)
    }

    /// Create a pHash hasher with custom hash dimensions.
    ///
    /// The DCT is computed on an image twice the hash width and height,
    /// then only the low-frequency components are kept. Square sizes work
    /// best.
    pub fn with_size(width: u32, height: u32) -> Self {
        Self {
            hash_width: width,
            hash_height: height,
        }
    }

    /// Get the hash width.
    pub fn hash_width(&self) -> u32 {
        self.hash_width
    }

    /// Get the hash height.
    pub fn hash_height(&self) -> u32 {
        self.hash_height
    }

    /// Get the total hash bits.
    pub fn hash_bits(&self) -> u32 {
        self.hash_width * self.hash_height
    }

    fn build_hasher(&self) -> image_hasher::Hasher {
        HasherConfig::new()
            .hash_alg(HashAlg::Median)
            .preproc_dct()
            .hash_size(self.hash_width, self.hash_height)
            .to_hasher()
    }
}

impl FrameHasher for PHasher {
    type Hash = ImageHash;

    fn hash_frame(&self, image: &RgbaImage) -> Self::Hash {
        self.build_hasher().hash_image(image)
    }

    fn distance(&self, a: &Self::Hash, b: &Self::Hash) -> u32 {
        a.dist(b)
    }

    fn name(&self) -> &'static str {
        "phash"
    }

    fn suggested_threshold(&self) -> u32 {
        // pHash can tolerate slightly more difference due to its robustness
        let base_bits = 64;
        let actual_bits = self.hash_bits();
        (8 * actual_bits / base_bits).max(5)
    }
}
