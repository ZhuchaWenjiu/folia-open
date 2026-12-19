use iced::widget::{container, row, text, Column};
use iced::{Alignment, Background, Element, Length};

use crate::app::{App, Message};
use crate::theme;
use crate::views::{circle_btn, spacer};

/// Monet-style lyric page: big per-word highlighted line, grey next line, pink wave at the bottom.
pub fn view(app: &App) -> Element<'_, Message> {
    let p = &app.playback;

    let header = row![
        circle_btn("‹", Message::OpenHome),
        Column::new()
            .push(text(p.title.clone()).size(15).color(theme::TEXT))
            .push(text(p.artist.clone()).size(11).color(theme::MUTED))
            .spacing(2)
            .width(Length::Fill),
        circle_btn("⚙", Message::CycleRepeat),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let (cur, _) = app.active_line().unwrap_or((0, 0.0));
    let lines = &app.lyrics.lines;
    let mut lyric_items: Vec<Element<'_, Message>> = Vec::new();
    if cur > 0 {
        if let Some(prev) = lines.get(cur - 1) {
            lyric_items.push(text(prev.text.clone()).size(15).color(theme::FAINT).into());
        }
    }
    if let Some(line) = lines.get(cur) {
        let mut words: Vec<Element<'_, Message>> = Vec::new();
        for w in &line.words {
            let sung = p.position_seconds >= w.start_seconds;
            words.push(
                text(w.text.clone())
                    .size(34)
                    .color(if sung { theme::TEXT } else { theme::FAINT })
                    .into(),
            );
        }
        lyric_items.push(row(words).spacing(6).align_y(Alignment::Center).into());
    }
    if let Some(next) = lines.get(cur + 1) {
        lyric_items.push(text(next.text.clone()).size(17).color(theme::MUTED).into());
    }

    let lyrics_area = container(
        Column::with_children(lyric_items)
            .spacing(26)
            .align_x(Alignment::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Alignment::Center)
    .align_y(Alignment::Center);

    let bars: Vec<Element<'_, Message>> = app
        .spectrum
        .iter()
        .map(|amp| {
            container(text("").size(1))
                .width(Length::Fixed(4.0))
                .height(Length::Fixed(6.0 + 30.0 * amp.clamp(0.0, 1.0)))
                .style(|_| container::Style {
                    background: Some(Background::Color(theme::ALPHA_ACCENT)),
                    border: theme::rounded(2.0),
                    ..Default::default()
                })
                .into()
        })
        .collect();

    let wave = container(
        row(bars)
            .spacing(2)
            .align_y(Alignment::End)
            .height(Length::Fixed(36.0)),
    )
    .width(Length::Fill)
    .align_x(Alignment::Center);

    let footer = row![
        container(text("高品质").size(10).color(theme::ACCENT))
            .padding([3, 8])
            .style(theme::accent_pill),
        text("网易云").size(10).color(theme::MUTED),
        spacer(),
        text(format!("{} / {}", crate::views::fmt_time(p.position_seconds), crate::views::fmt_time(p.duration_seconds)))
            .size(10)
            .color(theme::FAINT),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    Column::new()
        .push(header)
        .push(lyrics_area)
        .push(wave)
        .push(footer)
        .spacing(10)
        .height(Length::Fill)
        .into()
}
