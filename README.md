# perceptual-radon

Rust implementation of the libpHash Radon image digest using 180 central projections.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-radon.git perceptual-radon
```

```rust
use perceptual_radon::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_radon::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<u8>` holds 40 coefficient bytes. Center both vectors by subtracting their means and find the highest normalized correlation across circular shifts. The source comparator scores zero when either centered vector has zero norm.

The algorithm smooths the luma plane, samples 180 lines through the image center and transforms their normalized variances. A constant variance profile yields 40 zero bytes.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/aetilius/pHash/tree/e5bdad184f88c6d0e43f188c634b5e2e10ab7779/src>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
