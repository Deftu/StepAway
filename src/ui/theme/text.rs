use gpui::{FontWeight, Styled, px};

/// Defign text styles.
pub trait TextStyles: Styled + Sized {
    fn heading_4(self) -> Self {
        self.text_size(px(16.))
            .line_height(px(24.))
            .font_weight(FontWeight::SEMIBOLD)
    }

    fn body_base(self) -> Self {
        self.text_size(px(14.))
            .line_height(px(20.))
            .font_weight(FontWeight::NORMAL)
    }

    fn body_sm(self) -> Self {
        self.text_size(px(12.))
            .line_height(px(16.))
            .font_weight(FontWeight::NORMAL)
    }

    fn label_lg(self) -> Self {
        self.text_size(px(14.))
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
    }

    fn label_base(self) -> Self {
        self.text_size(px(12.))
            .line_height(px(16.))
            .font_weight(FontWeight::MEDIUM)
    }

    fn overline(self) -> Self {
        self.text_size(px(11.))
            .line_height(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
    }
}

impl<T: Styled> TextStyles for T {}
