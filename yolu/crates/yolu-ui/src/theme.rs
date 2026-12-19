//! Palette sampled from the v0.1.5 recording (dark theme only; the recording is dark).

use iced::widget::container;
use iced::{Background, Border, Color};

pub const BG: Color = Color::from_rgb(0.039, 0.039, 0.047); // #0A0A0C
pub const CARD: Color = Color::from_rgb(0.090, 0.090, 0.102); // #17171A
pub const CARD_HI: Color = Color::from_rgb(0.125, 0.125, 0.145); // #202025
pub const PILL: Color = Color::from_rgb(0.153, 0.153, 0.176); // #27272D
pub const TEXT: Color = Color::from_rgb(0.949, 0.949, 0.965); // #F2F2F6
pub const MUTED: Color = Color::from_rgb(0.541, 0.541, 0.580); // #8A8A94
pub const FAINT: Color = Color::from_rgb(0.361, 0.361, 0.400); // #5C5C66
pub const ACCENT: Color = Color::from_rgb(1.0, 0.541, 0.541); // #FF8A8A
pub const ACCENT_DIM: Color = Color::from_rgb(0.263, 0.149, 0.157); // #43262A
pub const BLUE: Color = Color::from_rgb(0.498, 0.839, 0.941); // #7FD6F0
pub const ALPHA_ACCENT: Color = Color { r: 1.0, g: 0.541, b: 0.541, a: 0.85 };

pub fn alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

pub fn card(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(CARD)),
        border: iced::border::rounded(18.0),
        ..Default::default()
    }
}

pub fn card_hi(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(CARD_HI)),
        border: iced::border::rounded(14.0),
        ..Default::default()
    }
}

pub fn pill(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(PILL)),
        border: iced::border::rounded(999.0),
        ..Default::default()
    }
}

pub fn accent_pill(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(ACCENT_DIM)),
        border: iced::border::rounded(999.0),
        ..Default::default()
    }
}

pub fn rounded(radius: f32) -> Border {
    iced::border::rounded(radius)
}

/// Deterministic placeholder cover color (real build will draw decoded artwork).
pub fn cover_color(i: usize) -> Color {
    const PALETTE: [Color; 8] = [
        Color::from_rgb(0.35, 0.16, 0.14),
        Color::from_rgb(0.16, 0.20, 0.32),
        Color::from_rgb(0.32, 0.24, 0.12),
        Color::from_rgb(0.12, 0.26, 0.24),
        Color::from_rgb(0.28, 0.14, 0.30),
        Color::from_rgb(0.34, 0.30, 0.16),
        Color::from_rgb(0.15, 0.15, 0.36),
        Color::from_rgb(0.30, 0.20, 0.24),
    ];
    PALETTE[i % PALETTE.len()]
}
