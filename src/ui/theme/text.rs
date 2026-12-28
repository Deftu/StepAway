use gpui::{FontFeatures, FontWeight, Pixels, Styled, px};
use std::sync::Arc;

/// Defign text styles.
pub trait TextStyles: Styled + Sized {
    fn heading_2(self) -> Self {
        style(self, px(22.), px(28.), 750.)
    }

    fn heading_4(self) -> Self {
        style(self, px(15.), px(20.), 700.)
    }

    fn body_base(self) -> Self {
        style(self, px(14.), px(20.), 400.)
    }

    fn body_sm(self) -> Self {
        style(self, px(12.5), px(18.), 400.)
    }

    fn label_lg(self) -> Self {
        style(self, px(14.), px(20.), 600.)
    }

    fn label_sm(self) -> Self {
        style(self, px(12.), px(16.), 600.)
    }

    fn wordmark(self) -> Self {
        style(self, px(15.), px(18.), 700.)
    }

    /// Digits of equal width, so that a changing number does not move its surroundings.
    fn tabular(self) -> Self {
        self.font_features(FontFeatures(Arc::new(vec![("tnum".into(), 1)])))
    }
}

impl<T: Styled> TextStyles for T {}

fn style<T: Styled>(element: T, size: Pixels, line_height: Pixels, weight: f32) -> T {
    element
        .text_size(size)
        .line_height(line_height)
        .font_weight(FontWeight(weight))
}
