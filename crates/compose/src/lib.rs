//! The drawing side of the shell. Containers live in the system compositor, which animates
//! them on its own; what is inside them is painted with Direct2D only when it changes.
pub mod effect;
pub mod fluid;
pub mod frame;
pub mod gfx;
pub mod glass;
pub mod painter;
pub mod pace;
pub mod parts;
pub mod play;
pub mod seam;
pub mod thumbs;
pub mod verses;

pub use fluid::{Border, Bulge, Fluid, Side, Skin};
pub use gfx::{Gfx, Layer};
pub use glass::{Backdrop, Glass, GlassStyle, Shape};
pub use seam::{Seam, Wall};
pub use painter::{Align, Bitmap, Painter, TextStyle};
pub use thumbs::{Coming, Path, Thumbs};
