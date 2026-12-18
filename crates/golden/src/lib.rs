//! Golden-image tests for SnipeFilm's renderer (test-only crate; the library is empty).
//!
//! `tests/golden.rs` builds small procedural projects (no media files), renders one frame of each
//! through the CPU reference compositor (`snipefilm-render`) and compares it with a committed PNG
//! in `goldens/` using `snipefilm_testkit::golden`. The same scenes are composited on the GPU
//! (`snipefilm-gpu`) when an adapter is available and compared with the CPU result.
//!
//! Regenerate references with `SNIPEFILM_BLESS=1 cargo test -p snipefilm-golden`.
