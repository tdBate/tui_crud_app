use crate::elements::tui_item::TuiItem;

pub struct TextBox {
    pub base: TuiItem,
    pub value: String,
}

impl TextBox {
    pub fn is_hovered(&self, x: u16, y: u16) -> bool {
        let vertical = self.base.x < x && self.base.x + self.base.width > x;
        let horizontal = self.base.y < y && self.base.y + self.base.height > y;

        if horizontal && vertical {
            return true;
        }

        false
    }

    pub fn draw(&self) -> String {
        let top = "-".repeat(self.base.width.into());
        let text_column = format!(
            "|{}{}|\r\n",
            self.value,
            " ".repeat(usize::from(self.base.width).saturating_sub(self.value.len()))
        );
        let column = format!("|{}|\r\n", " ".repeat(self.base.width.into()));

        format!(
            " {}\r\n{}{} {}",
            top,
            text_column,
            column.repeat(self.base.height as usize - 3 as usize),
            top
        )
    }
}
