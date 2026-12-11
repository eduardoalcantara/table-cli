//! Renderização ASCII: largura, quebra de linha, alinhamento, cores e moldura.
//!
//! Strategy: `AsciiRenderer` implementa `TableRenderer` e compõe os módulos internos.

mod align;
mod ascii;
mod color;
mod layout;
mod width;

pub use align::{detect_terminal_columns, left_indent, resolve_columns, FALLBACK_COLUMNS};
pub use ascii::{render_with_style, AsciiRenderer};
pub use color::{paint, ColorCodes};
pub use layout::prepare;
pub use width::{display_width, strip_ansi};
