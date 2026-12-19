use iced::widget::{button, column, container, row, scrollable, text, Column};
use iced::{Alignment, Background, Element, Length};
use yolu_core::CollectionCard;

use crate::app::{App, HomeTab, Message};
use crate::theme;
use crate::views::{circle_btn, cover_box, pill, section_title, spacer};

fn search_pill() -> Element<'static, Message> {
    container(text("⌕  搜索歌曲或歌单").size(13).color(theme::MUTED))
        .padding([9, 16])
        .width(Length::Fill)
        .style(theme::pill)
        .into()
}

fn rec_card(card: &CollectionCard, index: usize) -> Element<'static, Message> {
    let tile: Element<'static, Message> = column![
        cover_box(112.0, index, 14.0),
        text(card.title.clone()).size(11).color(theme::TEXT),
        text(card.subtitle.clone()).size(10).color(theme::FAINT),
    ]
    .spacing(4)
    .width(Length::Fixed(112.0))
    .into();
    button(tile)
        .padding(0)
        .style(|_t: &iced::Theme, _s: button::Status| button::Style {
            background: None,
            text_color: theme::TEXT,
            border: theme::rounded(14.0),
            ..Default::default()
        })
        .on_press(Message::PlayIndex(index))
        .into()
}

fn rec_row<'a>(cards: impl Iterator<Item = &'a CollectionCard>, subtitle: &str, offset: usize) -> Element<'a, Message> {
    let mut items: Vec<Element<'a, Message>> = Vec::new();
    for (i, card) in cards.filter(|c| c.subtitle == subtitle).take(3).enumerate() {
        items.push(rec_card(card, offset + i));
    }
    row(items).spacing(12).into()
}

fn section_head(title: &'static str, actions: bool) -> Element<'static, Message> {
    let mut items: Vec<Element<'static, Message>> = vec![section_title(title), spacer()];
    if actions {
        items.push(pill("展开", false, Message::PlayIndex(0)));
        items.push(pill("播放全部", false, Message::PlayIndex(0)));
    }
    row(items).spacing(8).align_y(Alignment::Center).into()
}

/// "发现" tab of the home page, mirroring the v0.1.5 recording (dark theme).
pub fn view(app: &App) -> Element<'_, Message> {
    let top = row![
        circle_btn("◉", Message::SetTab(HomeTab::Mine)),
        search_pill(),
        circle_btn("⚙", Message::SetTab(HomeTab::Mine)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let tabs = container(
        row![
            pill("我的", app.tab == HomeTab::Mine, Message::SetTab(HomeTab::Mine)),
            pill("发现", app.tab == HomeTab::Explore, Message::SetTab(HomeTab::Explore)),
        ]
        .spacing(4),
    )
    .width(Length::Fill)
    .align_x(Alignment::Center);

    let body: Element<'_, Message> = if app.tab == HomeTab::Mine {
        container(
            column![
                text("我的").size(22).color(theme::TEXT),
                text("本地音乐 · 歌单 · 最近播放").size(12).color(theme::MUTED),
            ]
            .spacing(6),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .into()
    } else {
        let home = &app.home;
        let sections: Vec<Element<'_, Message>> = vec![
            section_head("推荐歌单", false),
            rec_row(home.cards.iter(), "推荐歌单", 0),
            section_head("多元旋律之旅", true),
            crate::views::explore_grid(home, "多元旋律之旅"),
            section_head("新歌新碟", true),
            crate::views::explore_grid(home, "新歌新碟"),
            section_head("网易云音乐的雷达歌单", false),
            rec_row(home.cards.iter(), "网易云音乐的雷达歌单", 4),
            section_head("专属场景歌单", false),
            rec_row(home.cards.iter(), "专属场景歌单", 7),
            section_head("视频合辑", false),
            rec_row(home.cards.iter(), "专属场景歌单", 7),
        ];
        scrollable(Column::with_children(sections).spacing(12).width(Length::Fill))
            .height(Length::Fill)
            .into()
    };

    column![top, tabs, body].spacing(10).height(Length::Fill).into()
}
