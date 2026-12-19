// Generated default implementations + demo data for the UI prototype.
// Do not edit by hand; regenerate with baseline/apk/gen_rust.py.

#![allow(clippy::all, unused_variables)]

use crate::bridge::{WallBoard, YoluBridge};
use crate::error::BridgeError;
use crate::types::*;

pub struct MockBridge {
    pub tracks: Vec<LibraryTrack>,
    pub playback: std::sync::Mutex<PlaybackSnapshot>,
    pub home: HomeSnapshot,
    pub lyrics: LyricSnapshot,
    pub platforms: Vec<PlatformInfo>,
    pub sources: CustomSourcesSnapshot,
    pub ai: AiSnapshot,
    pub scan: ScanSnapshot,
    pub session: SessionSnapshot,
    pub license: LicenseSnapshot,
    pub spectrum: Vec<f32>,
}

impl MockBridge {
    pub fn demo() -> Self {
        Self {
            tracks: demo_tracks(),
            playback: std::sync::Mutex::new(demo_playback()),
            home: demo_home(),
            lyrics: demo_lyrics(),
            platforms: demo_platforms(),
            sources: demo_sources(),
            ai: demo_ai(),
            scan: ScanSnapshot::default(),
            session: SessionSnapshot::default(),
            license: LicenseSnapshot { state: LicenseState::Active, plan: "Free trial".into(), ..Default::default() },
            spectrum: demo_spectrum(),
        }
    }
}

impl YoluBridge for MockBridge {
    fn account_profile(&self, arg0: String) -> Result<AccountProfileSnapshot, BridgeError> { Ok(AccountProfileSnapshot::default()) }
    fn activate_license(&self, arg0: String) -> Result<LicenseSnapshot, BridgeError> { Ok(LicenseSnapshot::default()) }
    fn add_music_folder(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn ai_status(&self) -> Result<AiSnapshot, BridgeError> { Ok(self.ai.clone()) }
    fn analyze_ai_cadence_lyrics(&self, arg0: String, arg1: Vec<LyricLine>) -> Result<Vec<CadenceLineRecord>, BridgeError> { Ok(Vec<CadenceLineRecord>::default()) }
    fn append_to_queue(&self, arg0: Vec<LibraryTrack>) -> Result<i32, BridgeError> { Ok(i32::default()) }
    fn artwork(&self) -> Result<Vec<u8>, BridgeError> { Ok(Vec<u8>::default()) }
    fn audio_output(&self) -> Result<AudioOutputSnapshot, BridgeError> { Ok(AudioOutputSnapshot::default()) }
    fn audio_pipeline(&self) -> Result<AudioPipelineSnapshot, BridgeError> { Ok(AudioPipelineSnapshot::default()) }
    fn audio_quality(&self) -> Result<String, BridgeError> { Ok(String::default()) }
    fn audio_quality_for(&self, arg0: String) -> Result<String, BridgeError> { Ok(String::default()) }
    fn audio_spectrum(&self, arg0: i32) -> Result<Vec<f32>, BridgeError> { Ok(self.spectrum.clone()) }
    fn begin_collection(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn begin_home(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn begin_login(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn begin_logout(&self) -> Result<(), BridgeError> { Ok(()) }
    fn begin_logout_provider(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn begin_search(&self, arg0: String, arg1: i32) -> Result<(), BridgeError> { Ok(()) }
    fn begin_search_filtered(&self, arg0: String, arg1: String, arg2: String, arg3: i32) -> Result<(), BridgeError> { Ok(()) }
    fn begin_update_check(&self, arg0: UpdateSource, arg1: UpdateChannel, arg2: String, arg3: String, arg4: String) -> Result<(), BridgeError> { Ok(()) }
    fn begin_update_download(&self) -> Result<(), BridgeError> { Ok(()) }
    fn cache_usage_bytes(&self) -> Result<i64, BridgeError> { Ok(i64::default()) }
    fn cached_ai_cover_accent(&self, arg0: String) -> Result<u32, BridgeError> { Ok(u32::default()) }
    fn cancel_download(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn cancel_login(&self) -> Result<(), BridgeError> { Ok(()) }
    fn cancel_scan(&self) -> Result<(), BridgeError> { Ok(()) }
    fn cancel_sleep_timer(&self) -> Result<SleepTimerSnapshot, BridgeError> { Ok(SleepTimerSnapshot::default()) }
    fn check_license_offline(&self) -> Result<LicenseSnapshot, BridgeError> { Ok(LicenseSnapshot::default()) }
    fn chorus_intensity(&self) -> Result<f32, BridgeError> { Ok(f32::default()) }
    fn cleanup_old_updates(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn clear_ai_beat_cache(&self) -> Result<(), BridgeError> { Ok(()) }
    fn clear_ai_cadence_cache(&self) -> Result<(), BridgeError> { Ok(()) }
    fn clear_ai_cover_accent_cache(&self) -> Result<(), BridgeError> { Ok(()) }
    fn clear_ai_sections_cache(&self) -> Result<(), BridgeError> { Ok(()) }
    fn clear_diagnostic_log(&self) -> Result<(), BridgeError> { Ok(()) }
    fn clear_disk_cache(&self) -> Result<i64, BridgeError> { Ok(i64::default()) }
    fn clear_finished_downloads(&self) -> Result<(), BridgeError> { Ok(()) }
    fn clear_local_license(&self) -> Result<(), BridgeError> { Ok(()) }
    fn clear_play_history(&self) -> Result<(), BridgeError> { Ok(()) }
    fn clear_queue(&self) -> Result<(), BridgeError> { Ok(()) }
    fn collection_page(&self, arg0: String) -> Result<CollectionPage, BridgeError> { Ok(CollectionPage::default()) }
    fn collection_subscribed(&self, arg0: String) -> Result<i32, BridgeError> { Ok(i32::default()) }
    fn configure_license_device(&self, arg0: String, arg1: String, arg2: String, arg3: String, arg4: String) -> Result<String, BridgeError> { Ok(String::default()) }
    fn configure_monet(&self, arg0: MonetOptions) -> Result<(), BridgeError> { Ok(()) }
    fn configure_nebbia(&self, arg0: NebbiaOptions) -> Result<(), BridgeError> { Ok(()) }
    fn cover(&self, arg0: i64, arg1: i32) -> Result<CoverImage, BridgeError> { Ok(CoverImage::default()) }
    fn cover_lookup(&self, arg0: String) -> Result<CoverLookup, BridgeError> { Ok(CoverLookup::default()) }
    fn create_playlist(&self, arg0: String, arg1: String) -> Result<CollectionCard, BridgeError> { Ok(CollectionCard::default()) }
    fn current_beat_map(&self) -> Result<BeatMapSnapshot, BridgeError> { Ok(BeatMapSnapshot::default()) }
    fn current_chorus_ranges(&self) -> Result<Vec<ChorusSegment>, BridgeError> { Ok(Vec<ChorusSegment>::default()) }
    fn current_lyrics_lines(&self) -> Result<Vec<LyricLine>, BridgeError> { Ok(self.lyrics.lines.clone()) }
    fn current_lyrics_source(&self) -> Result<LyricsSourceInfo, BridgeError> { Ok(LyricsSourceInfo::default()) }
    fn current_section_markers(&self) -> Result<Vec<f64>, BridgeError> { Ok(Vec<f64>::default()) }
    fn current_song_sections(&self) -> Result<Vec<SongSectionRecord>, BridgeError> { Ok(Vec<SongSectionRecord>::default()) }
    fn custom_sources_snapshot(&self) -> Result<CustomSourcesSnapshot, BridgeError> { Ok(self.sources.clone()) }
    fn cycle_repeat(&self) -> Result<RepeatMode, BridgeError> { let mut p = self.playback.lock().unwrap(); p.repeat_mode = match p.repeat_mode { RepeatMode::Off => RepeatMode::One, RepeatMode::One => RepeatMode::All, RepeatMode::All => RepeatMode::Shuffle, RepeatMode::Shuffle => RepeatMode::Off }; Ok(p.repeat_mode) }
    fn dark_theme(&self) -> Result<bool, BridgeError> { Ok(true) }
    fn delete_playlist(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn diagnostic_log_stats(&self) -> Result<DiagnosticLogStats, BridgeError> { Ok(DiagnosticLogStats::default()) }
    fn download_directory(&self) -> Result<String, BridgeError> { Ok(String::default()) }
    fn download_online_track(&self, arg0: LibraryTrack, arg1: String) -> Result<String, BridgeError> { Ok(String::default()) }
    fn download_tasks(&self) -> Result<Vec<DownloadTask>, BridgeError> { Ok(Vec<DownloadTask>::default()) }
    fn enqueue_next(&self, arg0: Vec<LibraryTrack>) -> Result<(), BridgeError> { Ok(()) }
    fn explore_tracks(&self, arg0: String) -> Result<Vec<ExploreCard>, BridgeError> { Ok(Vec<ExploreCard>::default()) }
    fn export_diagnostic_log(&self, arg0: String) -> Result<String, BridgeError> { Ok(String::default()) }
    fn extract_ai_cover_accent(&self, arg0: String, arg1: Vec<u8>) -> Result<u32, BridgeError> { Ok(u32::default()) }
    fn home_snapshot(&self, arg0: String) -> Result<HomeSnapshot, BridgeError> { Ok(self.home.clone()) }
    fn home_tab(&self) -> Result<String, BridgeError> { Ok("explore".into()) }
    fn import_custom_source_text(&self, arg0: String) -> Result<CustomSourcesSnapshot, BridgeError> { Ok(CustomSourcesSnapshot::default()) }
    fn import_custom_source_url(&self, arg0: String) -> Result<CustomSourcesSnapshot, BridgeError> { Ok(CustomSourcesSnapshot::default()) }
    fn install_ai_asset(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn install_monet_mask_filter(&self, arg0: MonetMaskFilter) -> Result<(), BridgeError> { Ok(()) }
    fn install_nebbia_strokes(&self, arg0: Vec<u8>) -> Result<bool, BridgeError> { Ok(bool::default()) }
    fn is_cadence_ready(&self) -> Result<bool, BridgeError> { Ok(bool::default()) }
    fn is_owned_playlist(&self, arg0: String) -> Result<bool, BridgeError> { Ok(bool::default()) }
    fn is_u2netp_ready(&self) -> Result<bool, BridgeError> { Ok(bool::default()) }
    fn label(&self, arg0: String) -> Result<String, BridgeError> { Ok(String::default()) }
    fn language_preference(&self) -> Result<String, BridgeError> { Ok(String::default()) }
    fn like_comment(&self, arg0: String, arg1: String, arg2: String, arg3: bool) -> Result<(), BridgeError> { Ok(()) }
    fn like_song(&self, arg0: String, arg1: String, arg2: bool) -> Result<(), BridgeError> { Ok(()) }
    fn liked_song_ids(&self, arg0: String) -> Result<Vec<String>, BridgeError> { Ok(Vec<String>::default()) }
    fn login_phone(&self, arg0: String, arg1: String, arg2: String, arg3: PhoneDeviceInfo) -> Result<SessionSnapshot, BridgeError> { Ok(SessionSnapshot::default()) }
    fn login_snapshot(&self) -> Result<LoginSnapshot, BridgeError> { Ok(LoginSnapshot::default()) }
    fn lyrics(&self) -> Result<LyricSnapshot, BridgeError> { Ok(self.lyrics.clone()) }
    fn monet_landscape_layout(&self, arg0: f32, arg1: f32, arg2: f32, arg3: f32, arg4: f32, arg5: f32) -> Result<Vec<f32>, BridgeError> { Ok(Vec<f32>::default()) }
    fn monet_ticker_bounds(&self) -> Result<Vec<f32>, BridgeError> { Ok(Vec<f32>::default()) }
    fn monet_ticker_lines(&self) -> Result<Vec<MonetTickerLine>, BridgeError> { Ok(Vec<MonetTickerLine>::default()) }
    fn move_custom_source(&self, arg0: String, arg1: i32) -> Result<CustomSourcesSnapshot, BridgeError> { Ok(CustomSourcesSnapshot::default()) }
    fn move_queue_item(&self, arg0: i32, arg1: i32) -> Result<(), BridgeError> { Ok(()) }
    fn music_folder(&self) -> Result<String, BridgeError> { Ok(String::default()) }
    fn music_folders(&self) -> Result<Vec<String>, BridgeError> { Ok(vec!["/storage/emulated/0/Music".into()]) }
    fn next(&self) -> Result<(), BridgeError> { let mut p = self.playback.lock().unwrap(); let last = p.queue_length.saturating_sub(1); let n = (p.queue_index + 1).min(last.max(0)); p.queue_index = n; if let Some(t) = self.tracks.get(n as usize) { p.title = t.title.clone(); p.artist = t.artist.clone(); p.duration_seconds = t.duration_seconds; p.position_seconds = 0.0; p.has_next = (n as usize + 1) < self.tracks.len(); p.has_previous = n > 0; } Ok(()) }
    fn output_mode(&self) -> Result<String, BridgeError> { Ok(String::default()) }
    fn owned_playlists(&self, arg0: String) -> Result<Vec<CollectionCard>, BridgeError> { Ok(Vec<CollectionCard>::default()) }
    fn pause(&self) -> Result<(), BridgeError> { self.playback.lock().unwrap().state = TransportState::Paused; Ok(()) }
    fn personal_fm(&self) -> Result<Vec<LibraryTrack>, BridgeError> { Ok(Vec<LibraryTrack>::default()) }
    fn platforms(&self) -> Result<Vec<PlatformInfo>, BridgeError> { Ok(self.platforms.clone()) }
    fn play(&self) -> Result<(), BridgeError> { self.playback.lock().unwrap().state = TransportState::Playing; Ok(()) }
    fn play_history(&self) -> Result<Vec<LibraryTrack>, BridgeError> { Ok(Vec<LibraryTrack>::default()) }
    fn play_index(&self, arg0: i32) -> Result<(), BridgeError> { let mut p = self.playback.lock().unwrap(); if let Some(t) = self.tracks.get(arg0 as usize) { *p = PlaybackSnapshot { title: t.title.clone(), artist: t.artist.clone(), album: t.album.clone(), duration_seconds: t.duration_seconds, state: TransportState::Playing, queue_index: arg0, queue_length: self.tracks.len() as i32, has_next: (arg0 as usize + 1) < self.tracks.len(), has_previous: arg0 > 0, ..p.clone() }; } Ok(()) }
    fn play_library(&self, arg0: i32) -> Result<(), BridgeError> { Ok(()) }
    fn play_single_track(&self, arg0: LibraryTrack) -> Result<(), BridgeError> { Ok(()) }
    fn play_tracks(&self, arg0: Vec<LibraryTrack>, arg1: i32) -> Result<(), BridgeError> { Ok(()) }
    fn playback_cover(&self, arg0: String, arg1: String) -> Result<CoverLookup, BridgeError> { Ok(CoverLookup::default()) }
    fn previous(&self) -> Result<(), BridgeError> { let mut p = self.playback.lock().unwrap(); let n = (p.queue_index - 1).max(0); p.queue_index = n; if let Some(t) = self.tracks.get(n as usize) { p.title = t.title.clone(); p.artist = t.artist.clone(); p.duration_seconds = t.duration_seconds; p.position_seconds = 0.0; p.has_next = (n as usize + 1) < self.tracks.len(); p.has_previous = n > 0; } Ok(()) }
    fn probe_current_track_qualities(&self) -> Result<Vec<QualityProbeItem>, BridgeError> { Ok(Vec<QualityProbeItem>::default()) }
    fn probe_custom_sources(&self) -> Result<CustomSourcesSnapshot, BridgeError> { Ok(CustomSourcesSnapshot::default()) }
    fn prune_disk_cache(&self) -> Result<(), BridgeError> { Ok(()) }
    fn queue(&self) -> Result<Vec<LibraryTrack>, BridgeError> { Ok(self.tracks.clone()) }
    fn record_crash(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn recorder_packages(&self) -> Result<Vec<String>, BridgeError> { Ok(Vec<String>::default()) }
    fn remove_ai_asset(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn remove_custom_source(&self, arg0: String) -> Result<CustomSourcesSnapshot, BridgeError> { Ok(CustomSourcesSnapshot::default()) }
    fn remove_music_folder(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn remove_queue_item(&self, arg0: i32) -> Result<(), BridgeError> { Ok(()) }
    fn rename_local_track(&self, arg0: i64, arg1: String) -> Result<LibraryTrack, BridgeError> { Ok(LibraryTrack::default()) }
    fn reply_comment(&self, arg0: String, arg1: String, arg2: String, arg3: String) -> Result<(), BridgeError> { Ok(()) }
    fn request_covers(&self, arg0: Vec<CoverAsk>) -> Result<(), BridgeError> { Ok(()) }
    fn reset_update_state(&self) -> Result<(), BridgeError> { Ok(()) }
    fn retry_download(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn retry_monet_lyrics(&self, arg0: i64, arg1: String, arg2: String) -> Result<(), BridgeError> { Ok(()) }
    fn scan_snapshot(&self) -> Result<ScanSnapshot, BridgeError> { Ok(self.scan.clone()) }
    fn search_snapshot(&self) -> Result<SearchSnapshot, BridgeError> { Ok(SearchSnapshot::default()) }
    fn seed_bundled_sources(&self, arg0: Vec<String>) -> Result<CustomSourcesSnapshot, BridgeError> { Ok(CustomSourcesSnapshot::default()) }
    fn seek(&self, arg0: f64) -> Result<(), BridgeError> { self.playback.lock().unwrap().position_seconds = arg0; Ok(()) }
    fn seek_queue_item(&self, arg0: f64, arg1: i64, arg2: i32) -> Result<(), BridgeError> { Ok(()) }
    fn select_monet(&self, arg0: i64, arg1: String, arg2: String) -> Result<(), BridgeError> { Ok(()) }
    fn send_phone_code(&self, arg0: String, arg1: String, arg2: String, arg3: PhoneDeviceInfo) -> Result<PhoneCodeResult, BridgeError> { Ok(PhoneCodeResult::default()) }
    fn session_snapshot(&self) -> Result<SessionSnapshot, BridgeError> { Ok(self.session.clone()) }
    fn set_ai_provider_mode(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn set_ai_threads(&self, arg0: i32) -> Result<(), BridgeError> { Ok(()) }
    fn set_audio_cache_limit_gb(&self, arg0: i32) -> Result<(), BridgeError> { Ok(()) }
    fn set_audio_dry_fallback(&self, arg0: i64, arg1: bool) -> Result<(), BridgeError> { Ok(()) }
    fn set_audio_headroom_ready(&self, arg0: i64, arg1: bool) -> Result<(), BridgeError> { Ok(()) }
    fn set_audio_quality(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn set_audio_quality_for(&self, arg0: String, arg1: String) -> Result<(), BridgeError> { Ok(()) }
    fn set_bass_processing(&self, arg0: bool, arg1: f32, arg2: f32, arg3: f32) -> Result<(), BridgeError> { Ok(()) }
    fn set_collection_subscribed(&self, arg0: String, arg1: bool) -> Result<(), BridgeError> { Ok(()) }
    fn set_custom_source_enabled(&self, arg0: String, arg1: bool) -> Result<CustomSourcesSnapshot, BridgeError> { Ok(CustomSourcesSnapshot::default()) }
    fn set_custom_source_only(&self, arg0: bool) -> Result<CustomSourcesSnapshot, BridgeError> { Ok(CustomSourcesSnapshot::default()) }
    fn set_dark_theme(&self, arg0: bool) -> Result<(), BridgeError> { Ok(()) }
    fn set_diagnostic_logging(&self, arg0: bool) -> Result<(), BridgeError> { Ok(()) }
    fn set_home_tab(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn set_language_preference(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn set_low_power_audio(&self, arg0: bool) -> Result<(), BridgeError> { Ok(()) }
    fn set_lyrics_blur(&self, arg0: bool) -> Result<(), BridgeError> { Ok(()) }
    fn set_lyrics_style(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn set_music_folder(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn set_output_mode(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn set_output_volume(&self, arg0: f32) -> Result<(), BridgeError> { Ok(()) }
    fn set_prefer_gles_lyrics(&self, arg0: bool) -> Result<(), BridgeError> { Ok(()) }
    fn set_prefetch_mode(&self, arg0: PrefetchMode) -> Result<(), BridgeError> { Ok(()) }
    fn set_recording_sources(&self, arg0: Vec<String>, arg1: Vec<String>) -> Result<(), BridgeError> { Ok(()) }
    fn set_repeat(&self, arg0: RepeatMode) -> Result<(), BridgeError> { self.playback.lock().unwrap().repeat_mode = arg0; Ok(()) }
    fn set_sleep_timer_minutes(&self, arg0: i32, arg1: bool) -> Result<SleepTimerSnapshot, BridgeError> { Ok(SleepTimerSnapshot::default()) }
    fn set_sleep_timer_tracks(&self, arg0: i32) -> Result<SleepTimerSnapshot, BridgeError> { Ok(SleepTimerSnapshot::default()) }
    fn set_system_locale(&self, arg0: String) -> Result<(), BridgeError> { Ok(()) }
    fn set_system_muted(&self, arg0: bool) -> Result<(), BridgeError> { Ok(()) }
    fn set_volume(&self, arg0: f32) -> Result<(), BridgeError> { self.playback.lock().unwrap().volume = arg0; Ok(()) }
    fn signed_in_accounts(&self) -> Result<Vec<AccountSummary>, BridgeError> { Ok(Vec<AccountSummary>::default()) }
    fn sleep_timer(&self) -> Result<SleepTimerSnapshot, BridgeError> { Ok(SleepTimerSnapshot::default()) }
    fn start_free_trial(&self) -> Result<LicenseSnapshot, BridgeError> { Ok(LicenseSnapshot::default()) }
    fn start_scan(&self) -> Result<(), BridgeError> { Ok(()) }
    fn start_scan_with(&self, arg0: bool, arg1: i32, arg2: bool) -> Result<(), BridgeError> { Ok(()) }
    fn status(&self) -> Result<PlaybackSnapshot, BridgeError> { Ok(self.playback.lock().unwrap().clone()) }
    fn stop(&self) -> Result<(), BridgeError> { self.playback.lock().unwrap().state = TransportState::Idle; Ok(()) }
    fn supports_comments(&self, arg0: String) -> Result<bool, BridgeError> { Ok(bool::default()) }
    fn supports_create_playlist(&self, arg0: String) -> Result<bool, BridgeError> { Ok(bool::default()) }
    fn supports_delete_playlist(&self, arg0: String) -> Result<bool, BridgeError> { Ok(bool::default()) }
    fn supports_phone_login(&self, arg0: String) -> Result<bool, BridgeError> { Ok(bool::default()) }
    fn supports_playlist_mutations(&self, arg0: String) -> Result<bool, BridgeError> { Ok(bool::default()) }
    fn switch_current_lyrics_source(&self, arg0: String, arg1: i32) -> Result<LyricsSourceInfo, BridgeError> { Ok(LyricsSourceInfo::default()) }
    fn switch_provider(&self, arg0: String) -> Result<bool, BridgeError> { Ok(bool::default()) }
    fn sync_license_policy(&self) -> Result<LicenseSnapshot, BridgeError> { Ok(LicenseSnapshot::default()) }
    fn text(&self, arg0: String, arg1: String) -> Result<String, BridgeError> { Ok(String::default()) }
    fn track(&self, arg0: i64) -> Result<LibraryTrack, BridgeError> { Ok(LibraryTrack::default()) }
    fn track_comment_replies(&self, arg0: String, arg1: String, arg2: String, arg3: i32, arg4: i32, arg5: String) -> Result<TrackCommentPage, BridgeError> { Ok(TrackCommentPage::default()) }
    fn track_comments(&self, arg0: String, arg1: String, arg2: String, arg3: i32, arg4: i32, arg5: String) -> Result<TrackCommentPage, BridgeError> { Ok(TrackCommentPage::default()) }
    fn tracks(&self) -> Result<Vec<LibraryTrack>, BridgeError> { Ok(self.tracks.clone()) }
    fn trim_memory(&self) -> Result<(), BridgeError> { Ok(()) }
    fn update_playlist_tracks(&self, arg0: String, arg1: String, arg2: Vec<LibraryTrack>, arg3: bool) -> Result<(), BridgeError> { Ok(()) }
    fn update_snapshot(&self) -> Result<UpdateSnapshot, BridgeError> { Ok(UpdateSnapshot::default()) }
    fn verify_license_online(&self) -> Result<LicenseSnapshot, BridgeError> { Ok(LicenseSnapshot::default()) }
    fn version(&self) -> Result<String, BridgeError> { Ok("0.1.5".into()) }
    fn volume(&self) -> Result<f32, BridgeError> { Ok(self.playback.lock().unwrap().volume) }
}

/// Trivial in-memory WallBoard so the UI can drive the cover-wall prototype.
pub struct MockWallBoard {
    pub pose: WallPose,
}

impl Default for MockWallBoard {
    fn default() -> Self { Self { pose: WallPose::default() } }
}

impl WallBoard for MockWallBoard {
    fn begin_flip(&mut self, arg0: f32, arg1: f32, arg2: f64) { let _ = (&arg0, &arg1, &arg2); }
    fn begin_wave(&mut self, arg0: f64) { let _ = (&arg0); }
    fn clear_shift(&mut self) { let _ = &mut self; }
    fn frame(&mut self, arg0: f64) -> bool { let _ = (&arg0); false }
    fn hit(&mut self, arg0: f32, arg1: f32, arg2: i32) -> i32 { let _ = (&arg0, &arg1, &arg2); Default::default() }
    fn pan_x(&mut self) -> f32 { let _ = &mut self; Default::default() }
    fn pan_y(&mut self) -> f32 { let _ = &mut self; Default::default() }
    fn placed(&mut self, arg0: i32, arg1: f64, arg2: bool) -> Vec<PlacedTile> { let _ = (&arg0, &arg1, &arg2); Default::default() }
    fn pointer_down(&mut self, arg0: f32, arg1: f32, arg2: f64) { let _ = (&arg0, &arg1, &arg2); }
    fn pointer_move(&mut self, arg0: f32, arg1: f32, arg2: f64) -> bool { let _ = (&arg0, &arg1, &arg2); false }
    fn pointer_up(&mut self, arg0: f64) -> PointerEnd { let _ = (&arg0); Default::default() }
    fn pose(&mut self, arg0: f32, arg1: f32, arg2: f32, arg3: f32, arg4: f64, arg5: bool) -> WallPose { let _ = (&arg0, &arg1, &arg2, &arg3, &arg4, &arg5); self.pose }
    fn resize(&mut self, arg0: f32, arg1: f32) { let _ = (&arg0, &arg1); }
    fn shift_running(&mut self, arg0: f64) -> bool { let _ = (&arg0); false }
    fn tiles(&mut self, arg0: i32) -> Vec<WallTile> { let _ = (&arg0); Default::default() }
}

// Demo data mirroring the user's v0.1.5 screen recording (baseline/recording/frames).

fn demo_tracks() -> Vec<LibraryTrack> {
    vec![
        LibraryTrack {
            id: 1, title: "以爱为囚".into(), artist: "满舒克".into(), album: "以爱为囚".into(),
            album_artist: "满舒克".into(), provider: "netease".into(), online_id: "1901371647".into(),
            duration_seconds: 197.0, bitrate: 320, sample_rate: 44100, bit_depth: 16,
            format: "mp3".into(), has_cover: true, cover_url: String::new(), ..Default::default()
        },
        LibraryTrack {
            id: 2, title: "Drive You Home".into(), artist: "王嘉尔 / Internet Money".into(),
            album: "Drive You Home".into(), album_artist: "王嘉尔".into(), provider: "netease".into(),
            online_id: "1866606946".into(), duration_seconds: 198.0, bitrate: 320, sample_rate: 44100,
            bit_depth: 16, format: "mp3".into(), has_cover: true, cover_url: String::new(), ..Default::default()
        },
        LibraryTrack {
            id: 3, title: "我要找到你".into(), artist: "冯提莫".into(), album: "我要找到你".into(),
            provider: "netease".into(), duration_seconds: 233.0, bitrate: 320, sample_rate: 44100,
            bit_depth: 16, format: "mp3".into(), has_cover: true, ..Default::default()
        },
        LibraryTrack {
            id: 4, title: "天公不作美".into(), artist: "Stake".into(), album: "天公不作美".into(),
            provider: "netease".into(), duration_seconds: 214.0, bitrate: 320, sample_rate: 44100,
            bit_depth: 16, format: "mp3".into(), has_cover: true, ..Default::default()
        },
        LibraryTrack {
            id: 5, title: "大雾".into(), artist: "未知歌手".into(), album: "大雾".into(),
            provider: "netease".into(), duration_seconds: 241.0, bitrate: 320, sample_rate: 44100,
            bit_depth: 16, format: "mp3".into(), has_cover: true, ..Default::default()
        },
    ]
}

fn demo_playback() -> PlaybackSnapshot {
    PlaybackSnapshot {
        title: "以爱为囚".into(), artist: "满舒克".into(), album: "以爱为囚".into(),
        provider: "netease".into(), online_id: "1901371647".into(), track_id: 1,
        duration_seconds: 197.0, position_seconds: 14.0, volume: 1.0,
        state: TransportState::Playing, repeat_mode: RepeatMode::All,
        queue_index: 0, queue_length: 5, queue_generation: 1,
        has_next: true, has_previous: false, loading: false,
        current_lyric: "去向往的远方".into(), ..Default::default()
    }
}

fn demo_home() -> HomeSnapshot {
    let rec = |key: &str, title: &str, sub: &str, count: i32| CollectionCard {
        key: key.into(), title: title.into(), subtitle: sub.into(), kind: "playlist".into(),
        cover_url: String::new(), track_count: count,
    };
    let ex = |key: &str, title: &str, sub: &str, section: &str, section_title: &str, artist: &str, idx: i32| ExploreCard {
        key: key.into(), title: title.into(), subtitle: sub.into(), cover_url: String::new(),
        artists: vec![ExploreArtist { key: artist.into(), name: artist.into() }],
        playable: true, section: section.into(), section_title: section_title.into(),
        track_index: idx, album_key: String::new(),
    };
    HomeSnapshot {
        loading: false,
        error: String::new(),
        cards: vec![
            rec("rec-1", "当季候风吹起｜有些歌只属于这个季节", "推荐歌单", 30),
            rec("rec-2", "中文超强踩点健身跑步BGM", "推荐歌单", 42),
            rec("rec-3", "打火影时听的歌", "推荐歌单", 24),
            rec("multi-1", "两岸·谢谢一辈子·把烦恼带走", "多元旋律之旅", 12),
            rec("radar-1", "华语私人订制", "网易云音乐的雷达歌单", 30),
            rec("radar-2", "时光雷达", "网易云音乐的雷达歌单", 30),
            rec("radar-3", "乐迷雷达", "网易云音乐的雷达歌单", 30),
            rec("scene-1", "晚餐音乐时光", "专属场景歌单", 20),
            rec("scene-2", "时光点唱机", "专属场景歌单", 25),
            rec("scene-3", "阅读好时光", "专属场景歌单", 18),
        ],
        explore: vec![
            ex("multi-1", "多元旋律之旅", "两岸·谢谢一辈子·把烦恼带走", "multi", "多元旋律之旅", "两岸", 0),
            ex("multi-2", "新歌新碟", "Free-Out 2026 Cypher·东方·不要逼", "new", "新歌新碟", "东方", 1),
            ex("radar-1", "听你爱的《Drive You Home》", "时光雷达", "radar", "网易云音乐的雷达歌单", "王嘉尔 / Internet Money", 2),
            ex("radar-2", "听你爱的越来越不懂", "华语私人订制", "radar", "网易云音乐的雷达歌单", "蔡健雅", 3),
            ex("scene-1", "晚餐音乐时光", "享受美味少不了音乐", "scene", "专属场景歌单", "满舒克", 4),
        ],
        session: demo_session(),
    }
}

fn demo_session() -> SessionSnapshot {
    SessionSnapshot { avatar_url: String::new(), nickname: String::new(), phase: SessionPhase::SignedOut, provider: String::new(), user_id: String::new() }
}

fn demo_lyrics() -> LyricSnapshot {
    let word = |text: &str, start: f64, end: f64| LyricWord { text: text.into(), start_seconds: start, end_seconds: end };
    let line = |text: &str, start: f64, end: f64, words: Vec<LyricWord>| LyricLine { text: text.into(), start_seconds: start, end_seconds: end, words };
    let lines = vec![
        line("还任凭命运的", 0.0, 4.0, vec![word("还", 0.0, 0.8), word("任凭", 0.8, 2.2), word("命运的", 2.2, 4.0)]),
        line("无止尽的一场噩梦", 4.0, 9.0, vec![word("无止尽的", 4.0, 6.0), word("一场", 6.0, 7.2), word("噩梦", 7.2, 9.0)]),
        line("怎么敢奢求你能够懂", 9.0, 14.0, vec![word("怎么敢", 9.0, 10.5), word("奢求", 10.5, 11.8), word("你能够懂", 11.8, 14.0)]),
        line("去向往的远方", 14.0, 19.0, vec![word("去向往的", 14.0, 16.0), word("远方", 16.0, 19.0)]),
        line("怎么可能开口说我没爱上你", 19.0, 25.0, vec![word("怎么可能", 19.0, 21.0), word("开口说", 21.0, 22.5), word("我没爱上你", 22.5, 25.0)]),
        line("别让它碎后拼凑", 25.0, 30.0, vec![word("别让它", 25.0, 26.5), word("碎后", 26.5, 28.0), word("拼凑", 28.0, 30.0)]),
    ];
    LyricSnapshot { line_index: 0, lines, word_index: 0 }
}

fn demo_platforms() -> Vec<PlatformInfo> {
    let p = |id: &str, name: &str, short: &str, letter: &str, color: i32| PlatformInfo {
        id: id.into(), name: name.into(), short_name: short.into(), letter: letter.into(),
        color, login_title: format!("登录{name}"), login_note: String::new(),
    };
    vec![
        p("netease", "网易云音乐", "网易云", "网", 0xFFD33A2C),
        p("kugou", "酷狗音乐", "酷狗", "酷", 0xFF2E7CF6),
        p("qq", "QQ音乐", "QQ音乐", "Q", 0xFFF7D046),
        p("bodian", "波点音乐", "波点", "波", 0xFF3ED6A8),
    ]
}

fn demo_sources() -> CustomSourcesSnapshot {
    let s = |id: &str, name: &str, ver: &str, enabled: bool, status: &str, latency: i32| CustomSourceItem {
        id: id.into(), name: name.into(), version: ver.into(), enabled, status: status.into(),
        latency_ms: latency, author: String::new(), description: String::new(),
        platforms: vec!["网易云".into(), "QQ".into(), "酷狗".into(), "酷我".into()],
    };
    CustomSourcesSnapshot {
        custom_only: false,
        items: vec![
            s("xinglan", "星澜聚合音源", "v4.0.2", true, "可用", 120),
            s("jiexiang", "杰翔聚合音源", "v2.3.0", true, "可用", 180),
            s("fish", "fish_music", "v1.9.0", true, "不可用", 0),
        ],
    }
}

fn demo_ai() -> AiSnapshot {
    let a = |key: &str, total: i64, installed: bool, downloading: bool, progress: i64| AiAssetSnapshot {
        key: key.into(), total_bytes: total, downloaded_bytes: progress, installed,
        downloading, disk_bytes: if installed { total } else { 0 }, error: String::new(),
    };
    AiSnapshot {
        active_provider: "cpu".into(), provider_mode: "auto".into(),
        runtime: a("onnxruntime", 8_300_000, false, false, 0),
        beat_this: a("beat_this", 6_900_000, false, false, 0),
        u2netp: a("u2netp", 3_700_000, false, false, 0),
        cadence: a("cadence_tiny", 6_400_000, false, false, 0),
        linkseg: a("linkseg", 1_200_000, false, false, 0),
        cached_beats_count: 0, cached_cadence_count: 0, cached_cover_accents_count: 0, cached_sections_count: 0,
        inference_threads: 4, max_inference_threads: 8, last_beat_info: String::new(),
    }
}

fn demo_spectrum() -> Vec<f32> {
    // Deterministic pseudo spectrum so the wave in the lyric page moves with playback.
    (0..48).map(|i| {
        let x = i as f32 / 48.0;
        let env = (x * std::f32::consts::PI).sin().powf(0.6);
        let a = ((i * 7) % 11) as f32 / 11.0;
        let b = ((i * 13 + 5) % 7) as f32 / 7.0;
        (env * (0.35 + 0.45 * a + 0.2 * b)).clamp(0.05, 1.0)
    }).collect()
}
