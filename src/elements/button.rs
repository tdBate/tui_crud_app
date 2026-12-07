use crate::elements::tui_item::TuiItem;

pub struct Button {
    pub base: TuiItem,
}

impl Button {
    pub fn is_hovered(&self, x: u16, y: u16) -> bool {
        let vertical = self.base.x < x && self.base.x + self.base.width > x;
        let horizontal = self.base.y < y && self.base.y + self.base.height > y;

        if horizontal && vertical {
            return true;
        }

        false
    }

    pub fn draw_button(&self) -> String {
        let top = "-".repeat(self.base.width.into());
        let column = format!("|{}|\r\n", " ".repeat(self.base.width.into()));

        format!(
            " {}\r\n{} {}",
            top,
            column.repeat(self.base.height.into()),
            top
        )
    }
}
