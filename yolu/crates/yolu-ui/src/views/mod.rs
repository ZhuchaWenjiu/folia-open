pub mod home;
pub mod lyrics;
pub mod mini_player;

use iced::widget::{button, container, text};
use iced::{Alignment, Background, Color, Element, Length};
use yolu_core::HomeSnapshot;

use crate::app::{App, Message, Page};
use crate::theme;

pub fn root(app: &App) -> Element<'_, Message> {
    let page: Element<'_, Message> = match app.page {
        Page::Home => home::view(app),
        Page::Lyrics => lyrics::view(app),
    };
    container(
        iced::widget::column![
            container(page)
                .width(Length::Fill)
                .height(Length::Fill)
                .padding([10, 16]),
            container(mini_player::view(app)).padding([0, 16]),
        ]
        .spacing(4),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::Style {
        background: Some(Background::Color(theme::BG)),
        ..Default::default()
    })
    .into()
}

pub fn fmt_time(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Circular icon button (avatar / gear / back).
pub fn circle_btn(label: &'static str, message: Message) -> Element<'static, Message> {
    button(text(label).size(15).color(theme::TEXT))
        .width(38)
        .height(38)
        .padding(0)
        .style(|_theme: &iced::Theme, _status: button::Status| button::Style {
            background: Some(Background::Color(theme::CARD_HI)),
            text_color: theme::TEXT,
            border: theme::rounded(999.0),
            ..Default::default()
        })
        .on_press(message)
        .into()
}

/// Transparent icon button used inside cards and the mini player.
pub fn ghost_btn(label: &'static str, message: Message) -> Element<'static, Message> {
    button(text(label).size(15).color(theme::MUTED))
        .padding([2, 6])
        .style(|_theme: &iced::Theme, _status: button::Status| button::Style {
            background: None,
            text_color: theme::MUTED,
            border: theme::rounded(8.0),
            ..Default::default()
        })
        .on_press(message)
        .into()
}

/// Capsule button used for tabs and section actions.
pub fn pill(label: impl Into<String>, selected: bool, message: Message) -> Element<'static, Message> {
    let label = label.into();
    button(text(label).size(13).color(if selected { theme::TEXT } else { theme::MUTED }))
        .padding([6, 14])
        .style(move |_theme: &iced::Theme, _status: button::Status| button::Style {
            background: Some(Background::Color(if selected { theme::PILL } else { theme::CARD })),
            text_color: if selected { theme::TEXT } else { theme::MUTED },
            border: theme::rounded(999.0),
            ..Default::default()
        })
        .on_press(message)
        .into()
}

/// Placeholder artwork block; real build draws decoded covers from the core.
pub fn cover_box(size: f32, index: usize, radius: f32) -> Element<'static, Message> {
    container(text("").size(1))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_| container::Style {
            background: Some(Background::Color(theme::cover_color(index))),
            border: theme::rounded(radius),
            ..Default::default()
        })
        .into()
}

pub fn section_title(title: &'static str) -> Element<'static, Message> {
    text(title).size(17).color(theme::TEXT).into()
}

/// Small "title + subtitle" caption under a cover.
pub fn cover_caption(title: &str, subtitle: &str, width: f32) -> Element<'static, Message> {
    iced::widget::column![
        text(title.to_string()).size(12).color(theme::TEXT),
        text(subtitle.to_string()).size(10).color(theme::MUTED),
    ]
    .spacing(2)
    .width(Length::Fixed(width))
    .into()
}

pub fn align_row<'a>(items: Vec<Element<'a, Message>>, spacing: f32) -> Element<'a, Message> {
    iced::widget::Row::with_children(items)
        .spacing(spacing)
        .align_y(Alignment::Center)
        .into()
}

/// Cover-wall cards for one explore section (3 columns, 12 tiles like the recording).
pub fn explore_grid(snapshot: &HomeSnapshot, section: &str) -> Element<'static, Message> {
    let mut rows: Vec<Element<'static, Message>> = Vec::new();
    let mut current: Vec<Element<'static, Message>> = Vec::new();
    let mut n = 0usize;
    for card in snapshot.cards.iter().filter(|c| c.subtitle == section) {
        let w = 110.0;
        let tile = iced::widget::column![
            cover_box(w, n, 12.0),
            text(card.title.clone()).size(11).color(theme::TEXT),
        ]
        .spacing(4)
        .width(Length::Fixed(w));
        current.push(tile.into());
        n += 1;
        if current.len() == 3 {
            rows.push(iced::widget::Row::with_children(std::mem::take(&mut current)).spacing(10).into());
        }
    }
    if !current.is_empty() {
        rows.push(iced::widget::Row::with_children(current).spacing(10).into());
    }
    iced::widget::Column::with_children(rows).spacing(12).into()
}

pub fn spacer<'a>() -> Element<'a, Message> {
    container(text("")).width(Length::Fill).into()
}
