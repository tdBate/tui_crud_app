pub struct Button {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl Button {
    pub fn is_hovered(&self, x: u16, y: u16) -> bool {
        let vertical = self.x < x && self.x + self.width > x;
        let horizontal = self.y < y && self.y + self.height > y;

        if horizontal && vertical {
            return true;
        }

        false
    }

    pub fn draw_button(&self) -> String {
        let top = "-".repeat(self.width.into());
        let column = format!("|{}|\r\n", " ".repeat(self.width.into()));

        format!(" {}\r\n{} {}", top, column.repeat(self.height.into()), top)
    }
}
