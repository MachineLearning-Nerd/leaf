// Image rendering (Sixel/Kitty) - To be implemented in Phase 4

use super::detection::TerminalGraphics;

pub struct ImageRenderer {
    // TODO: Implement in Phase 4
}

impl ImageRenderer {
    pub fn new(_protocol: TerminalGraphics) -> Self {
        unimplemented!("ImageRenderer will be implemented in Phase 4")
    }

    pub fn render(&self, _image_data: &[u8]) -> crate::Result<()> {
        unimplemented!("ImageRenderer will be implemented in Phase 4")
    }
}
