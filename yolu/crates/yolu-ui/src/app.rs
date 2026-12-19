use std::sync::Arc;
use std::time::Duration;

use iced::{Element, Subscription, Task, Theme};
use yolu_core::{
    AiSnapshot, CustomSourcesSnapshot, HomeSnapshot, LibraryTrack, LyricSnapshot, MockBridge,
    PlatformInfo, PlaybackSnapshot, TransportState, YoluBridge,
};

use crate::views;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Lyrics,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeTab {
    Mine,
    Explore,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    TogglePlay,
    Next,
    Previous,
    PlayIndex(usize),
    SeekBy(f64),
    OpenLyrics,
    OpenHome,
    SetTab(HomeTab),
    CycleRepeat,
}

pub struct App {
    pub bridge: Arc<MockBridge>,
    pub page: Page,
    pub tab: HomeTab,
    pub playback: PlaybackSnapshot,
    pub tracks: Vec<LibraryTrack>,
    pub home: HomeSnapshot,
    pub lyrics: LyricSnapshot,
    pub platforms: Vec<PlatformInfo>,
    pub sources: CustomSourcesSnapshot,
    pub ai: AiSnapshot,
    pub spectrum: Vec<f32>,
    pub phase: f32,
    pub clock: f64,
}

impl App {
    pub fn boot() -> (Self, Task<Message>) {
        let bridge = Arc::new(MockBridge::demo());
        let playback = bridge.status().unwrap_or_default();
        let tracks = bridge.tracks().unwrap_or_default();
        let home = bridge.home_snapshot(String::from("explore")).unwrap_or_default();
        let lyrics = bridge.lyrics().unwrap_or_default();
        let platforms = bridge.platforms().unwrap_or_default();
        let sources = bridge.custom_sources_snapshot().unwrap_or_default();
        let ai = bridge.ai_status().unwrap_or_default();
        let spectrum = bridge.audio_spectrum(48).unwrap_or_default();
        let app = Self {
            bridge,
            page: Page::Home,
            tab: HomeTab::Explore,
            playback,
            tracks,
            home,
            lyrics,
            platforms,
            sources,
            ai,
            spectrum,
            phase: 0.0,
            clock: 0.0,
        };
        (app, Task::none())
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => self.tick(),
            Message::TogglePlay => {
                match self.playback.state {
                    TransportState::Playing => {
                        let _ = self.bridge.pause();
                    }
                    _ => {
                        let _ = self.bridge.play();
                    }
                }
                self.sync();
            }
            Message::Next => {
                let _ = self.bridge.next();
                self.sync();
            }
            Message::Previous => {
                let _ = self.bridge.previous();
                self.sync();
            }
            Message::PlayIndex(i) => {
                let _ = self.bridge.play_index(i as i32);
                self.sync();
            }
            Message::SeekBy(dt) => {
                let pos = (self.playback.position_seconds + dt)
                    .clamp(0.0, self.playback.duration_seconds.max(0.0));
                let _ = self.bridge.seek(pos);
                self.sync();
            }
            Message::OpenLyrics => self.page = Page::Lyrics,
            Message::OpenHome => self.page = Page::Home,
            Message::SetTab(tab) => self.tab = tab,
            Message::CycleRepeat => {
                let _ = self.bridge.cycle_repeat();
                self.sync();
            }
        }
        Task::none()
    }

    fn sync(&mut self) {
        if let Ok(p) = self.bridge.status() {
            self.playback = p;
        }
    }

    /// Advances playback position, lyric highlight and the spectrum envelope.
    fn tick(&mut self) {
        const DT: f64 = 0.06;
        self.clock += DT;
        if self.playback.state == TransportState::Playing {
            self.playback.position_seconds += DT;
            if self.playback.position_seconds >= self.playback.duration_seconds {
                let _ = self.bridge.next();
                self.sync();
            } else {
                let _ = self.bridge.seek(self.playback.position_seconds);
            }
        }
        self.phase += (DT as f32) * (2.4 + self.playback.volume * 1.6);
        let beat = (((self.clock * 1.9).sin() * 0.5 + 0.5) as f32).powf(2.0);
        let n = self.spectrum.len().max(1);
        for (i, amp) in self.spectrum.iter_mut().enumerate() {
            let x = i as f32 / n as f32;
            let wave = (self.phase + x * 9.0).sin() * 0.5 + 0.5;
            let shape = (i % 5) as f32 / 5.0;
            *amp = (0.12 + 0.55 * wave * (0.4 + 0.6 * beat) + 0.25 * shape).clamp(0.05, 1.0);
        }
    }

    /// (line index, seconds into that line) for the current playback position.
    pub fn active_line(&self) -> Option<(usize, f64)> {
        let pos = self.playback.position_seconds;
        let mut found = None;
        for (i, line) in self.lyrics.lines.iter().enumerate() {
            if pos >= line.start_seconds && pos < line.end_seconds {
                found = Some((i, pos - line.start_seconds));
            }
        }
        found.or(Some((0, 0.0)))
    }

    pub fn view(&self) -> Element<'_, Message> {
        views::root(self)
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    pub fn subscription(&self) -> Subscription<Message> {
        iced::time::every(Duration::from_millis(60)).map(|_| Message::Tick)
    }
}
