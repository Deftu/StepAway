use gpui::App;
use std::borrow::Cow;

const FONTS: [&[u8]; 6] = [
    include_bytes!("../../assets/fonts/Figtree-400.ttf"),
    include_bytes!("../../assets/fonts/Figtree-500.ttf"),
    include_bytes!("../../assets/fonts/Figtree-600.ttf"),
    include_bytes!("../../assets/fonts/Figtree-650.ttf"),
    include_bytes!("../../assets/fonts/Figtree-700.ttf"),
    include_bytes!("../../assets/fonts/Figtree-750.ttf"),
];

pub fn load(cx: &App) {
    let fonts = FONTS.into_iter().map(Cow::Borrowed).collect();
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        log::error!("Failed to load the bundled fonts: {err:#}");
    }
}
