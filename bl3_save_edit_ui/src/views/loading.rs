use iced::alignment::{Horizontal, Vertical};
use iced::{Color, Container, Length, Text};

use crate::bl3_ui::Bl3Message;
use crate::i18n::tr;
use crate::resources::fonts::{font_for_text, JETBRAINS_MONO};

pub fn view<'a>() -> Container<'a, Bl3Message> {
    let loading_text = Text::new(tr("Loading...", "加载中..."))
        .font(font_for_text(tr("Loading...", "加载中..."), JETBRAINS_MONO))
        .size(20)
        .color(Color::from_rgb8(220, 220, 220));

    Container::new(loading_text)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
}
