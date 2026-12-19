// Generated from folia-v0.1.5 classes.dex (uniffi metadata, field names and types).
// Do not edit by hand; regenerate with baseline/apk/gen_rust.py.

#![allow(clippy::all)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TransportState {
    #[default]
    Idle,

    Playing,

    Paused,

    Ended,

    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RepeatMode {
    #[default]
    Off,

    One,

    All,

    Shuffle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ScanPhase {
    #[default]
    Idle,

    Running,

    Done,

    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LoginPhase {
    #[default]
    Idle,

    Loading,

    Scanned,

    Waiting,

    Confirmed,

    Expired,

    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PhoneCodePhase {
    #[default]
    Sent,

    Captcha,

    TooFrequent,

    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SessionPhase {
    #[default]
    Resolving,

    SignedIn,

    SignedOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LicenseState {
    #[default]
    Unactivated,

    Active,

    Expired,

    NeedsOnline,

    Revoked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum UpdatePhase {
    #[default]
    Idle,

    Checking,

    Available,

    Downloading,

    Ready,

    UpToDate,

    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum UpdateChannel {
    #[default]
    Stable,

    Beta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum UpdateSource {
    #[default]
    Official,

    Github,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DownloadPhase {
    #[default]
    Queued,

    Downloading,

    Completed,

    Failed,

    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PrefetchMode {
    #[default]
    Off,

    Metered,

    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PlaybackIssue {
    #[default]
    SubscriptionRequired,

    CustomSourceUnavailable,
}

/// Data-carrying enum (Kotlin sealed class `CoverLookup`).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum CoverLookup {
    #[default]
    Pending,
    Ready { bytes: Vec<u8> },
    Missing,
}

/// Data-carrying enum (Kotlin sealed class `PointerEnd`).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum PointerEnd {
    #[default]
    None,
    Click { x: f32, y: f32 },
    Drag,
}

/// Callback interface `MonetMaskFilter` (v0.1.5: single method `blur`).
pub trait MonetMaskFilter: Send + Sync + 'static {
    fn blur(&self, pixels: Vec<u8>, width: i32, height: i32, radius: f32) -> MonetFilteredMask;
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AccountProfileSnapshot {
    pub create_days: i64,
    pub followers: i64,
    pub follows: i64,
    pub level: i32,
    pub level_progress: f32,
    pub listen_songs: i64,
    pub playlist_count: i64,
    pub signature: String,
    pub total_listen_secs: i64,
    pub vip_expires: String,
    pub vip_label: String,
    pub visitors: i64,
    pub week_listen_mins: i64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AccountSummary {
    pub avatar_url: String,
    pub nickname: String,
    pub provider: String,
    pub user_id: String,
    pub vip: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AiAssetSnapshot {
    pub disk_bytes: i64,
    pub downloaded_bytes: i64,
    pub downloading: bool,
    pub error: String,
    pub installed: bool,
    pub key: String,
    pub total_bytes: i64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AiSnapshot {
    pub active_provider: String,
    pub beat_this: AiAssetSnapshot,
    pub cached_beats_count: i32,
    pub cached_cadence_count: i32,
    pub cached_cover_accents_count: i32,
    pub cached_sections_count: i32,
    pub cadence: AiAssetSnapshot,
    pub inference_threads: i32,
    pub last_beat_info: String,
    pub linkseg: AiAssetSnapshot,
    pub max_inference_threads: i32,
    pub provider_mode: String,
    pub runtime: AiAssetSnapshot,
    pub u2netp: AiAssetSnapshot,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AudioOutputSnapshot {
    pub device: i32,
    pub error: i32,
    pub ready: bool,
    pub session: i32,
    pub token: i64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AudioPipelineSnapshot {
    pub active: bool,
    pub actual_perf: String,
    pub actual_quality: String,
    pub actual_sharing: String,
    pub backend: String,
    pub buffer_frames: i32,
    pub burst_frames: i32,
    pub output_sample_rate: i32,
    pub requested_mode: String,
    pub resampling: bool,
    pub source_channels: i32,
    pub source_format: String,
    pub source_sample_rate: i32,
    pub xruns: i32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct BeatMapSnapshot {
    pub analyzing: bool,
    pub beats: Vec<f64>,
    pub bpm: f32,
    pub downbeats: Vec<f64>,
    pub track_key: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CadenceLineRecord {
    pub line_index: i32,
    pub words: Vec<CadenceWordRecord>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CadenceWordRecord {
    pub emphasis: bool,
    pub emphasis_score: f32,
    pub end_utf16: i32,
    pub phrase_end: bool,
    pub start_utf16: i32,
    pub weak: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ChorusSegment {
    pub end_seconds: f64,
    pub start_seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CollectionCard {
    pub cover_url: String,
    pub key: String,
    pub kind: String,
    pub subtitle: String,
    pub title: String,
    pub track_count: i32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CollectionPage {
    pub artists: Vec<ExploreArtist>,
    pub error: String,
    pub key: String,
    pub loading: bool,
    pub title: String,
    pub tracks: Vec<LibraryTrack>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CoverAsk {
    pub height: i32,
    pub key: String,
    pub path: String,
    pub url: String,
    pub width: i32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CoverImage {
    pub height: i32,
    pub rgba: Vec<u8>,
    pub width: i32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CustomSourceItem {
    pub author: String,
    pub description: String,
    pub enabled: bool,
    pub id: String,
    pub latency_ms: i32,
    pub name: String,
    pub platforms: Vec<String>,
    pub status: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CustomSourcesSnapshot {
    pub custom_only: bool,
    pub items: Vec<CustomSourceItem>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DiagnosticLogStats {
    pub enabled: bool,
    pub line_count: i64,
    pub recent_lines: Vec<String>,
    pub size_bytes: i64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DownloadTask {
    pub album: String,
    pub artist: String,
    pub error: String,
    pub id: String,
    pub phase: DownloadPhase,
    pub provider: String,
    pub quality: String,
    pub saved_path: String,
    pub song_id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExploreArtist {
    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExploreCard {
    pub album_key: String,
    pub artists: Vec<ExploreArtist>,
    pub cover_url: String,
    pub key: String,
    pub playable: bool,
    pub section: String,
    pub section_title: String,
    pub subtitle: String,
    pub title: String,
    pub track_index: i32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct HomeSnapshot {
    pub cards: Vec<CollectionCard>,
    pub error: String,
    pub explore: Vec<ExploreCard>,
    pub loading: bool,
    pub session: SessionSnapshot,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LibraryTrack {
    pub album: String,
    pub album_artist: String,
    pub artist: String,
    pub bit_depth: i8,
    pub bitrate: i32,
    pub cover_url: String,
    pub disc_no: u32,
    pub duration_seconds: f64,
    pub format: String,
    pub has_cover: bool,
    pub id: i64,
    pub online_id: String,
    pub path: String,
    pub provider: String,
    pub sample_rate: i32,
    pub source_metadata: String,
    pub title: String,
    pub track_no: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LicenseSnapshot {
    pub device_id_short: String,
    pub enforcement_enabled: bool,
    pub expires_at: i64,
    pub free_trial_days: i32,
    pub key_masked: String,
    pub last_cloud_sync: i64,
    pub max_devices: i32,
    pub message: String,
    pub needs_cloud_refresh: bool,
    pub offline_until: i64,
    pub plan: String,
    pub state: LicenseState,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LoginSnapshot {
    pub message: String,
    pub modules: Vec<u8>,
    pub phase: LoginPhase,
    pub width: i32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LyricLine {
    pub end_seconds: f64,
    pub start_seconds: f64,
    pub text: String,
    pub words: Vec<LyricWord>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LyricSnapshot {
    pub line_index: i32,
    pub lines: Vec<LyricLine>,
    pub word_index: i32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LyricWord {
    pub end_seconds: f64,
    pub start_seconds: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LyricsSourceInfo {
    pub active_provider: String,
    pub candidate_count: i32,
    pub candidate_index: i32,
    pub is_overridden: bool,
    pub matched_label: String,
    pub native_provider: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MonetFilteredMask {
    pub height: i32,
    pub left: i32,
    pub pixels: Vec<u8>,
    pub top: i32,
    pub width: i32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MonetOptions {
    pub font_scale: f32,
    pub full_width_spectrum: bool,
    pub keyword_coloring: bool,
    pub line_spectrum: bool,
    pub portrait_offset: f32,
    pub portrait_path: String,
    pub show_description: bool,
    pub show_hanger: bool,
    pub show_spectrum: bool,
    pub square_portrait: bool,
    pub use_custom: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MonetTickerLine {
    pub end_ms: i64,
    pub start_ms: i64,
    pub text: String,
    pub translation: String,
    pub word_ends: Vec<i64>,
    pub word_times: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct NebbiaOptions {
    pub bus_speed: f32,
    pub finger_wipe: bool,
    pub font_scale: f32,
    pub mist: f32,
    pub neon: f32,
    pub rain_hit: f32,
    pub refog: f32,
    pub stroke_width: f32,
    pub write_speed: f32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PhoneCodeResult {
    pub message: String,
    pub phase: PhoneCodePhase,
    pub security_url: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PhoneDeviceInfo {
    pub android_id: String,
    pub mcc: String,
    pub mnc: String,
    pub net_type: String,
    pub open_udid2_seed_ms: i64,
    pub os_ver: String,
    pub phone_type: String,
    pub rom: String,
    pub ui_mode: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PlacedTile {
    pub alpha: f32,
    pub height: f32,
    pub index: i32,
    pub lift: f32,
    pub scale: f32,
    pub squeeze: f32,
    pub visible: bool,
    pub width: f32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PlatformInfo {
    pub color: i32,
    pub id: String,
    pub letter: String,
    pub login_note: String,
    pub login_title: String,
    pub name: String,
    pub short_name: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PlaybackSnapshot {
    pub album: String,
    pub artist: String,
    pub cover_url: String,
    pub current_lyric: String,
    pub duration_seconds: f64,
    pub has_next: bool,
    pub has_previous: bool,
    pub issue: PlaybackIssue,
    pub loading: bool,
    pub online_id: String,
    pub path: String,
    pub position_seconds: f64,
    pub provider: String,
    pub queue_generation: i64,
    pub queue_index: i32,
    pub queue_length: i32,
    pub repeat_mode: RepeatMode,
    pub state: TransportState,
    pub title: String,
    pub track_id: i64,
    pub volume: f32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct QualityProbeItem {
    pub actual_quality: String,
    pub extension: String,
    pub label: String,
    pub latency_ms: i32,
    pub quality_id: String,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ScanSnapshot {
    pub current_file: String,
    pub dirs_scanned: i32,
    pub error: String,
    pub filtered_short: i32,
    pub phase: ScanPhase,
    pub reading: i32,
    pub reading_total: i32,
    pub removed: i32,
    pub seen: i32,
    pub stage: String,
    pub total: i32,
    pub updated: i32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SearchSnapshot {
    pub alternatives: Vec<String>,
    pub error: String,
    pub has_more: bool,
    pub loading: bool,
    pub next_offset: i32,
    pub query: String,
    pub tracks: Vec<LibraryTrack>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub avatar_url: String,
    pub nickname: String,
    pub phase: SessionPhase,
    pub provider: String,
    pub user_id: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SleepTimerSnapshot {
    pub finish_current_track: bool,
    pub mode: String,
    pub remaining_seconds: i32,
    pub remaining_tracks: i32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SongSectionRecord {
    pub end_seconds: f64,
    pub label: String,
    pub start_seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TrackComment {
    pub author: String,
    pub avatar_url: String,
    pub content: String,
    pub id: String,
    pub images: Vec<TrackCommentImage>,
    pub liked: bool,
    pub liked_count: i64,
    pub location: String,
    pub replied_author: String,
    pub replied_content: String,
    pub reply_count: i64,
    pub time_ms: i64,
    pub voice: TrackCommentVoice,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TrackCommentImage {
    pub height: i32,
    pub url: String,
    pub width: i32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TrackCommentPage {
    pub has_more: bool,
    pub items: Vec<TrackComment>,
    pub next_cursor: String,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TrackCommentVoice {
    pub asr_text: String,
    pub duration_ms: i64,
    pub tag: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct UpdateSnapshot {
    pub apk_path: String,
    pub downloaded_bytes: i64,
    pub error: String,
    pub notes: String,
    pub phase: UpdatePhase,
    pub published_at: String,
    pub sha256: String,
    pub speed_bps: i64,
    pub target_id: String,
    pub total_bytes: i64,
    pub url: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct WallPose {
    pub alpha: f32,
    pub lift: f32,
    pub scale: f32,
    pub squeeze: f32,
    pub visible: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct WallTile {
    pub height: f32,
    pub index: i32,
    pub width: f32,
    pub x: f32,
    pub y: f32,
}
