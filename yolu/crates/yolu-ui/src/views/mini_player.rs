use iced::widget::{button, column, container, progress_bar, row, text};
use iced::{Alignment, Background, Element, Length};
use yolu_core::TransportState;

use crate::app::{App, Message};
use crate::theme;
use crate::views::{cover_box, fmt_time, ghost_btn, spacer};

/// Persistent bottom mini player ("以爱为囚 · 满舒克" bar in the recording).
pub fn view(app: &App) -> Element<'_, Message> {
    let p = &app.playback;
    let playing = p.state == TransportState::Playing;
    let progress = if p.duration_seconds > 0.0 {
        (p.position_seconds / p.duration_seconds).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };

    let top = row![
        button(cover_box(44.0, 0, 10.0))
            .padding(0)
            .style(|_t: &iced::Theme, _s: button::Status| button::Style {
                background: None,
                text_color: theme::TEXT,
                border: theme::rounded(10.0),
                ..Default::default()
            })
            .on_press(Message::OpenLyrics),
        column![
            text(p.title.clone()).size(14).color(theme::TEXT),
            text(format!("{} · {}", p.artist, p.album)).size(11).color(theme::MUTED),
        ]
        .spacing(2)
        .width(Length::Fill),
        ghost_btn("♡", Message::CycleRepeat),
        ghost_btn("≡", Message::OpenLyrics),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let bar = progress_bar(0.0..=1.0, progress)
        .girth(3)
        .length(Length::Fill)
        .style(|_t: &iced::Theme| progress_bar::Style {
            background: Background::Color(theme::CARD_HI),
            bar: Background::Color(theme::ACCENT),
            border: theme::rounded(2.0),
        });

    let timeline = row![
        text(fmt_time(p.position_seconds)).size(10).color(theme::MUTED),
        bar,
        text(format!("-{}", fmt_time(p.duration_seconds - p.position_seconds)))
            .size(10)
            .color(theme::MUTED),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let play_label: &'static str = if playing { "▮▮" } else { "▶" };
    let controls = row![
        ghost_btn("◁◁", Message::Previous),
        button(text(play_label).size(15).color(theme::BG))
            .width(44)
            .height(44)
            .padding(0)
            .style(|_t: &iced::Theme, _s: button::Status| button::Style {
                background: Some(Background::Color(theme::TEXT)),
                text_color: theme::BG,
                border: theme::rounded(999.0),
                ..Default::default()
            })
            .on_press(Message::TogglePlay),
        ghost_btn("▷▷", Message::Next),
        spacer(),
        ghost_btn("−10s", Message::SeekBy(-10.0)),
        ghost_btn("+10s", Message::SeekBy(10.0)),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let tags = row![
        container(text("高品质").size(10).color(theme::ACCENT))
            .padding([3, 8])
            .style(theme::accent_pill),
        text("网易云").size(10).color(theme::MUTED),
        spacer(),
        text(format!("队列 {}/{}", p.queue_index + 1, p.queue_length))
            .size(10)
            .color(theme::FAINT),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    container(column![top, timeline, controls, tags].spacing(8))
        .padding(14)
        .width(Length::Fill)
        .style(theme::card)
        .into()
}
