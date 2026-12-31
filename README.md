# Drawing | Rust Raster Graphics

A Rust exercise in geometric drawing, pixel rasterization and trait-based abstraction. It renders a collection of shapes into a 1,000 × 1,000 pixel canvas and saves the result to a PNG file.

## Quick start

Requires Rust and Cargo (edition 2021).

```bash
git clone https://github.com/oldvibe/drawing.git
cd drawing
cargo run
```

Open the generated `image.png` from the current directory. The demo draws a random line and point, a fixed rectangle and triangle, and randomized circles.

## Architecture

```mermaid
flowchart LR
    A[Shape parameters] --> B[Geometry algorithms]
    B --> C[Drawable trait]
    C --> D[Displayable pixel interface]
    D --> E[Raster image]
    E --> F[image.png]
```

- Shape types: `Point`, `Line`, `Rectangle`, `Triangle` and `Circle`.
- The `Drawable` trait defines drawing operations and default colors.
- The `Displayable` trait abstracts pixel output; the image implementation clips out-of-bounds coordinates.
- Geometry functions derive pixel positions, while the `raster` crate handles image storage and PNG export.
- The `rand` crate supplies random geometry.

| Location | Responsibility |
| --- | --- |
| [src/geometrical_shapes.rs](src/geometrical_shapes.rs) | Shape data, traits and drawing routines |
| [src/main.rs](src/main.rs) | Demo composition, clipped pixel output and PNG export |
| [Cargo.toml](Cargo.toml) | Dependency and package metadata |

## Verification

Run `cargo test` as a build check and inspect the generated image after `cargo run`. No automated tests are committed. This is an educational team project, not a production graphics library; contributor history remains available in Git.
