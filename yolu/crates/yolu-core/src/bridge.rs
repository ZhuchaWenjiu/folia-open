// Generated from folia-v0.1.5 libyolu_core.so uniffi symbols + classes.dex descriptors.
// Do not edit by hand; regenerate with baseline/apk/gen_rust.py.

#![allow(clippy::all)]

use crate::error::BridgeError;
use crate::types::*;

/// `YoluBridgeInterface` in v0.1.5 (185 methods, all synchronous over UniFFI).
pub trait YoluBridge: Send + Sync + 'static {
    /// Kotlin `accountProfile`
    fn account_profile(&self, arg0: String) -> Result<AccountProfileSnapshot, BridgeError>;
    /// Kotlin `activateLicense`
    fn activate_license(&self, arg0: String) -> Result<LicenseSnapshot, BridgeError>;
    /// Kotlin `addMusicFolder`
    fn add_music_folder(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `aiStatus`
    fn ai_status(&self) -> Result<AiSnapshot, BridgeError>;
    /// Kotlin `analyzeAiCadenceLyrics`
    fn analyze_ai_cadence_lyrics(&self, arg0: String, arg1: Vec<LyricLine>) -> Result<Vec<CadenceLineRecord>, BridgeError>;
    /// Kotlin `appendToQueue`
    fn append_to_queue(&self, arg0: Vec<LibraryTrack>) -> Result<i32, BridgeError>;
    /// Kotlin `artwork`
    fn artwork(&self) -> Result<Vec<u8>, BridgeError>;
    /// Kotlin `audioOutput`
    fn audio_output(&self) -> Result<AudioOutputSnapshot, BridgeError>;
    /// Kotlin `audioPipeline`
    fn audio_pipeline(&self) -> Result<AudioPipelineSnapshot, BridgeError>;
    /// Kotlin `audioQuality`
    fn audio_quality(&self) -> Result<String, BridgeError>;
    /// Kotlin `audioQualityFor`
    fn audio_quality_for(&self, arg0: String) -> Result<String, BridgeError>;
    /// Kotlin `audioSpectrum`
    fn audio_spectrum(&self, arg0: i32) -> Result<Vec<f32>, BridgeError>;
    /// Kotlin `beginCollection`
    fn begin_collection(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `beginHome`
    fn begin_home(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `beginLogin`
    fn begin_login(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `beginLogout`
    fn begin_logout(&self) -> Result<(), BridgeError>;
    /// Kotlin `beginLogoutProvider`
    fn begin_logout_provider(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `beginSearch`
    fn begin_search(&self, arg0: String, arg1: i32) -> Result<(), BridgeError>;
    /// Kotlin `beginSearchFiltered`
    fn begin_search_filtered(&self, arg0: String, arg1: String, arg2: String, arg3: i32) -> Result<(), BridgeError>;
    /// Kotlin `beginUpdateCheck`
    fn begin_update_check(&self, arg0: UpdateSource, arg1: UpdateChannel, arg2: String, arg3: String, arg4: String) -> Result<(), BridgeError>;
    /// Kotlin `beginUpdateDownload`
    fn begin_update_download(&self) -> Result<(), BridgeError>;
    /// Kotlin `cacheUsageBytes`
    fn cache_usage_bytes(&self) -> Result<i64, BridgeError>;
    /// Kotlin `cachedAiCoverAccent`
    fn cached_ai_cover_accent(&self, arg0: String) -> Result<u32, BridgeError>;
    /// Kotlin `cancelDownload`
    fn cancel_download(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `cancelLogin`
    fn cancel_login(&self) -> Result<(), BridgeError>;
    /// Kotlin `cancelScan`
    fn cancel_scan(&self) -> Result<(), BridgeError>;
    /// Kotlin `cancelSleepTimer`
    fn cancel_sleep_timer(&self) -> Result<SleepTimerSnapshot, BridgeError>;
    /// Kotlin `checkLicenseOffline`
    fn check_license_offline(&self) -> Result<LicenseSnapshot, BridgeError>;
    /// Kotlin `chorusIntensity`
    fn chorus_intensity(&self) -> Result<f32, BridgeError>;
    /// Kotlin `cleanupOldUpdates`
    fn cleanup_old_updates(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `clearAiBeatCache`
    fn clear_ai_beat_cache(&self) -> Result<(), BridgeError>;
    /// Kotlin `clearAiCadenceCache`
    fn clear_ai_cadence_cache(&self) -> Result<(), BridgeError>;
    /// Kotlin `clearAiCoverAccentCache`
    fn clear_ai_cover_accent_cache(&self) -> Result<(), BridgeError>;
    /// Kotlin `clearAiSectionsCache`
    fn clear_ai_sections_cache(&self) -> Result<(), BridgeError>;
    /// Kotlin `clearDiagnosticLog`
    fn clear_diagnostic_log(&self) -> Result<(), BridgeError>;
    /// Kotlin `clearDiskCache`
    fn clear_disk_cache(&self) -> Result<i64, BridgeError>;
    /// Kotlin `clearFinishedDownloads`
    fn clear_finished_downloads(&self) -> Result<(), BridgeError>;
    /// Kotlin `clearLocalLicense`
    fn clear_local_license(&self) -> Result<(), BridgeError>;
    /// Kotlin `clearPlayHistory`
    fn clear_play_history(&self) -> Result<(), BridgeError>;
    /// Kotlin `clearQueue`
    fn clear_queue(&self) -> Result<(), BridgeError>;
    /// Kotlin `collectionPage`
    fn collection_page(&self, arg0: String) -> Result<CollectionPage, BridgeError>;
    /// Kotlin `collectionSubscribed`
    fn collection_subscribed(&self, arg0: String) -> Result<i32, BridgeError>;
    /// Kotlin `configureLicenseDevice`
    fn configure_license_device(&self, arg0: String, arg1: String, arg2: String, arg3: String, arg4: String) -> Result<String, BridgeError>;
    /// Kotlin `configureMonet`
    fn configure_monet(&self, arg0: MonetOptions) -> Result<(), BridgeError>;
    /// Kotlin `configureNebbia`
    fn configure_nebbia(&self, arg0: NebbiaOptions) -> Result<(), BridgeError>;
    /// Kotlin `cover`
    fn cover(&self, arg0: i64, arg1: i32) -> Result<CoverImage, BridgeError>;
    /// Kotlin `coverLookup`
    fn cover_lookup(&self, arg0: String) -> Result<CoverLookup, BridgeError>;
    /// Kotlin `createPlaylist`
    fn create_playlist(&self, arg0: String, arg1: String) -> Result<CollectionCard, BridgeError>;
    /// Kotlin `currentBeatMap`
    fn current_beat_map(&self) -> Result<BeatMapSnapshot, BridgeError>;
    /// Kotlin `currentChorusRanges`
    fn current_chorus_ranges(&self) -> Result<Vec<ChorusSegment>, BridgeError>;
    /// Kotlin `currentLyricsLines`
    fn current_lyrics_lines(&self) -> Result<Vec<LyricLine>, BridgeError>;
    /// Kotlin `currentLyricsSource`
    fn current_lyrics_source(&self) -> Result<LyricsSourceInfo, BridgeError>;
    /// Kotlin `currentSectionMarkers`
    fn current_section_markers(&self) -> Result<Vec<f64>, BridgeError>;
    /// Kotlin `currentSongSections`
    fn current_song_sections(&self) -> Result<Vec<SongSectionRecord>, BridgeError>;
    /// Kotlin `customSourcesSnapshot`
    fn custom_sources_snapshot(&self) -> Result<CustomSourcesSnapshot, BridgeError>;
    /// Kotlin `cycleRepeat`
    fn cycle_repeat(&self) -> Result<RepeatMode, BridgeError>;
    /// Kotlin `darkTheme`
    fn dark_theme(&self) -> Result<bool, BridgeError>;
    /// Kotlin `deletePlaylist`
    fn delete_playlist(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `diagnosticLogStats`
    fn diagnostic_log_stats(&self) -> Result<DiagnosticLogStats, BridgeError>;
    /// Kotlin `downloadDirectory`
    fn download_directory(&self) -> Result<String, BridgeError>;
    /// Kotlin `downloadOnlineTrack`
    fn download_online_track(&self, arg0: LibraryTrack, arg1: String) -> Result<String, BridgeError>;
    /// Kotlin `downloadTasks`
    fn download_tasks(&self) -> Result<Vec<DownloadTask>, BridgeError>;
    /// Kotlin `enqueueNext`
    fn enqueue_next(&self, arg0: Vec<LibraryTrack>) -> Result<(), BridgeError>;
    /// Kotlin `exploreTracks`
    fn explore_tracks(&self, arg0: String) -> Result<Vec<ExploreCard>, BridgeError>;
    /// Kotlin `exportDiagnosticLog`
    fn export_diagnostic_log(&self, arg0: String) -> Result<String, BridgeError>;
    /// Kotlin `extractAiCoverAccent`
    fn extract_ai_cover_accent(&self, arg0: String, arg1: Vec<u8>) -> Result<u32, BridgeError>;
    /// Kotlin `homeSnapshot`
    fn home_snapshot(&self, arg0: String) -> Result<HomeSnapshot, BridgeError>;
    /// Kotlin `homeTab`
    fn home_tab(&self) -> Result<String, BridgeError>;
    /// Kotlin `importCustomSourceText`
    fn import_custom_source_text(&self, arg0: String) -> Result<CustomSourcesSnapshot, BridgeError>;
    /// Kotlin `importCustomSourceUrl`
    fn import_custom_source_url(&self, arg0: String) -> Result<CustomSourcesSnapshot, BridgeError>;
    /// Kotlin `installAiAsset`
    fn install_ai_asset(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `installMonetMaskFilter`
    fn install_monet_mask_filter(&self, arg0: std::sync::Arc<dyn MonetMaskFilter>) -> Result<(), BridgeError>;
    /// Kotlin `installNebbiaStrokes`
    fn install_nebbia_strokes(&self, arg0: Vec<u8>) -> Result<bool, BridgeError>;
    /// Kotlin `isCadenceReady`
    fn is_cadence_ready(&self) -> Result<bool, BridgeError>;
    /// Kotlin `isOwnedPlaylist`
    fn is_owned_playlist(&self, arg0: String) -> Result<bool, BridgeError>;
    /// Kotlin `isU2netpReady`
    fn is_u2netp_ready(&self) -> Result<bool, BridgeError>;
    /// Kotlin `label`
    fn label(&self, arg0: String) -> Result<String, BridgeError>;
    /// Kotlin `languagePreference`
    fn language_preference(&self) -> Result<String, BridgeError>;
    /// Kotlin `likeComment`
    fn like_comment(&self, arg0: String, arg1: String, arg2: String, arg3: bool) -> Result<(), BridgeError>;
    /// Kotlin `likeSong`
    fn like_song(&self, arg0: String, arg1: String, arg2: bool) -> Result<(), BridgeError>;
    /// Kotlin `likedSongIds`
    fn liked_song_ids(&self, arg0: String) -> Result<Vec<String>, BridgeError>;
    /// Kotlin `loginPhone`
    fn login_phone(&self, arg0: String, arg1: String, arg2: String, arg3: PhoneDeviceInfo) -> Result<SessionSnapshot, BridgeError>;
    /// Kotlin `loginSnapshot`
    fn login_snapshot(&self) -> Result<LoginSnapshot, BridgeError>;
    /// Kotlin `lyrics`
    fn lyrics(&self) -> Result<LyricSnapshot, BridgeError>;
    /// Kotlin `monetLandscapeLayout`
    fn monet_landscape_layout(&self, arg0: f32, arg1: f32, arg2: f32, arg3: f32, arg4: f32, arg5: f32) -> Result<Vec<f32>, BridgeError>;
    /// Kotlin `monetTickerBounds`
    fn monet_ticker_bounds(&self) -> Result<Vec<f32>, BridgeError>;
    /// Kotlin `monetTickerLines`
    fn monet_ticker_lines(&self) -> Result<Vec<MonetTickerLine>, BridgeError>;
    /// Kotlin `moveCustomSource`
    fn move_custom_source(&self, arg0: String, arg1: i32) -> Result<CustomSourcesSnapshot, BridgeError>;
    /// Kotlin `moveQueueItem`
    fn move_queue_item(&self, arg0: i32, arg1: i32) -> Result<(), BridgeError>;
    /// Kotlin `musicFolder`
    fn music_folder(&self) -> Result<String, BridgeError>;
    /// Kotlin `musicFolders`
    fn music_folders(&self) -> Result<Vec<String>, BridgeError>;
    /// Kotlin `next`
    fn next(&self) -> Result<(), BridgeError>;
    /// Kotlin `outputMode`
    fn output_mode(&self) -> Result<String, BridgeError>;
    /// Kotlin `ownedPlaylists`
    fn owned_playlists(&self, arg0: String) -> Result<Vec<CollectionCard>, BridgeError>;
    /// Kotlin `pause`
    fn pause(&self) -> Result<(), BridgeError>;
    /// Kotlin `personalFm`
    fn personal_fm(&self) -> Result<Vec<LibraryTrack>, BridgeError>;
    /// Kotlin `platforms`
    fn platforms(&self) -> Result<Vec<PlatformInfo>, BridgeError>;
    /// Kotlin `play`
    fn play(&self) -> Result<(), BridgeError>;
    /// Kotlin `playHistory`
    fn play_history(&self) -> Result<Vec<LibraryTrack>, BridgeError>;
    /// Kotlin `playIndex`
    fn play_index(&self, arg0: i32) -> Result<(), BridgeError>;
    /// Kotlin `playLibrary`
    fn play_library(&self, arg0: i32) -> Result<(), BridgeError>;
    /// Kotlin `playSingleTrack`
    fn play_single_track(&self, arg0: LibraryTrack) -> Result<(), BridgeError>;
    /// Kotlin `playTracks`
    fn play_tracks(&self, arg0: Vec<LibraryTrack>, arg1: i32) -> Result<(), BridgeError>;
    /// Kotlin `playbackCover`
    fn playback_cover(&self, arg0: String, arg1: String) -> Result<CoverLookup, BridgeError>;
    /// Kotlin `previous`
    fn previous(&self) -> Result<(), BridgeError>;
    /// Kotlin `probeCurrentTrackQualities`
    fn probe_current_track_qualities(&self) -> Result<Vec<QualityProbeItem>, BridgeError>;
    /// Kotlin `probeCustomSources`
    fn probe_custom_sources(&self) -> Result<CustomSourcesSnapshot, BridgeError>;
    /// Kotlin `pruneDiskCache`
    fn prune_disk_cache(&self) -> Result<(), BridgeError>;
    /// Kotlin `queue`
    fn queue(&self) -> Result<Vec<LibraryTrack>, BridgeError>;
    /// Kotlin `recordCrash`
    fn record_crash(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `recorderPackages`
    fn recorder_packages(&self) -> Result<Vec<String>, BridgeError>;
    /// Kotlin `removeAiAsset`
    fn remove_ai_asset(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `removeCustomSource`
    fn remove_custom_source(&self, arg0: String) -> Result<CustomSourcesSnapshot, BridgeError>;
    /// Kotlin `removeMusicFolder`
    fn remove_music_folder(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `removeQueueItem`
    fn remove_queue_item(&self, arg0: i32) -> Result<(), BridgeError>;
    /// Kotlin `renameLocalTrack`
    fn rename_local_track(&self, arg0: i64, arg1: String) -> Result<LibraryTrack, BridgeError>;
    /// Kotlin `replyComment`
    fn reply_comment(&self, arg0: String, arg1: String, arg2: String, arg3: String) -> Result<(), BridgeError>;
    /// Kotlin `requestCovers`
    fn request_covers(&self, arg0: Vec<CoverAsk>) -> Result<(), BridgeError>;
    /// Kotlin `resetUpdateState`
    fn reset_update_state(&self) -> Result<(), BridgeError>;
    /// Kotlin `retryDownload`
    fn retry_download(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `retryMonetLyrics`
    fn retry_monet_lyrics(&self, arg0: i64, arg1: String, arg2: String) -> Result<(), BridgeError>;
    /// Kotlin `scanSnapshot`
    fn scan_snapshot(&self) -> Result<ScanSnapshot, BridgeError>;
    /// Kotlin `searchSnapshot`
    fn search_snapshot(&self) -> Result<SearchSnapshot, BridgeError>;
    /// Kotlin `seedBundledSources`
    fn seed_bundled_sources(&self, arg0: Vec<String>) -> Result<CustomSourcesSnapshot, BridgeError>;
    /// Kotlin `seek`
    fn seek(&self, arg0: f64) -> Result<(), BridgeError>;
    /// Kotlin `seekQueueItem`
    fn seek_queue_item(&self, arg0: f64, arg1: i64, arg2: i32) -> Result<(), BridgeError>;
    /// Kotlin `selectMonet`
    fn select_monet(&self, arg0: i64, arg1: String, arg2: String) -> Result<(), BridgeError>;
    /// Kotlin `sendPhoneCode`
    fn send_phone_code(&self, arg0: String, arg1: String, arg2: String, arg3: PhoneDeviceInfo) -> Result<PhoneCodeResult, BridgeError>;
    /// Kotlin `sessionSnapshot`
    fn session_snapshot(&self) -> Result<SessionSnapshot, BridgeError>;
    /// Kotlin `setAiProviderMode`
    fn set_ai_provider_mode(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `setAiThreads`
    fn set_ai_threads(&self, arg0: i32) -> Result<(), BridgeError>;
    /// Kotlin `setAudioCacheLimitGb`
    fn set_audio_cache_limit_gb(&self, arg0: i32) -> Result<(), BridgeError>;
    /// Kotlin `setAudioDryFallback`
    fn set_audio_dry_fallback(&self, arg0: i64, arg1: bool) -> Result<(), BridgeError>;
    /// Kotlin `setAudioHeadroomReady`
    fn set_audio_headroom_ready(&self, arg0: i64, arg1: bool) -> Result<(), BridgeError>;
    /// Kotlin `setAudioQuality`
    fn set_audio_quality(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `setAudioQualityFor`
    fn set_audio_quality_for(&self, arg0: String, arg1: String) -> Result<(), BridgeError>;
    /// Kotlin `setBassProcessing`
    fn set_bass_processing(&self, arg0: bool, arg1: f32, arg2: f32, arg3: f32) -> Result<(), BridgeError>;
    /// Kotlin `setCollectionSubscribed`
    fn set_collection_subscribed(&self, arg0: String, arg1: bool) -> Result<(), BridgeError>;
    /// Kotlin `setCustomSourceEnabled`
    fn set_custom_source_enabled(&self, arg0: String, arg1: bool) -> Result<CustomSourcesSnapshot, BridgeError>;
    /// Kotlin `setCustomSourceOnly`
    fn set_custom_source_only(&self, arg0: bool) -> Result<CustomSourcesSnapshot, BridgeError>;
    /// Kotlin `setDarkTheme`
    fn set_dark_theme(&self, arg0: bool) -> Result<(), BridgeError>;
    /// Kotlin `setDiagnosticLogging`
    fn set_diagnostic_logging(&self, arg0: bool) -> Result<(), BridgeError>;
    /// Kotlin `setHomeTab`
    fn set_home_tab(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `setLanguagePreference`
    fn set_language_preference(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `setLowPowerAudio`
    fn set_low_power_audio(&self, arg0: bool) -> Result<(), BridgeError>;
    /// Kotlin `setLyricsBlur`
    fn set_lyrics_blur(&self, arg0: bool) -> Result<(), BridgeError>;
    /// Kotlin `setLyricsStyle`
    fn set_lyrics_style(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `setMusicFolder`
    fn set_music_folder(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `setOutputMode`
    fn set_output_mode(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `setOutputVolume`
    fn set_output_volume(&self, arg0: f32) -> Result<(), BridgeError>;
    /// Kotlin `setPreferGlesLyrics`
    fn set_prefer_gles_lyrics(&self, arg0: bool) -> Result<(), BridgeError>;
    /// Kotlin `setPrefetchMode`
    fn set_prefetch_mode(&self, arg0: PrefetchMode) -> Result<(), BridgeError>;
    /// Kotlin `setRecordingSources`
    fn set_recording_sources(&self, arg0: Vec<String>, arg1: Vec<String>) -> Result<(), BridgeError>;
    /// Kotlin `setRepeat`
    fn set_repeat(&self, arg0: RepeatMode) -> Result<(), BridgeError>;
    /// Kotlin `setSleepTimerMinutes`
    fn set_sleep_timer_minutes(&self, arg0: i32, arg1: bool) -> Result<SleepTimerSnapshot, BridgeError>;
    /// Kotlin `setSleepTimerTracks`
    fn set_sleep_timer_tracks(&self, arg0: i32) -> Result<SleepTimerSnapshot, BridgeError>;
    /// Kotlin `setSystemLocale`
    fn set_system_locale(&self, arg0: String) -> Result<(), BridgeError>;
    /// Kotlin `setSystemMuted`
    fn set_system_muted(&self, arg0: bool) -> Result<(), BridgeError>;
    /// Kotlin `setVolume`
    fn set_volume(&self, arg0: f32) -> Result<(), BridgeError>;
    /// Kotlin `signedInAccounts`
    fn signed_in_accounts(&self) -> Result<Vec<AccountSummary>, BridgeError>;
    /// Kotlin `sleepTimer`
    fn sleep_timer(&self) -> Result<SleepTimerSnapshot, BridgeError>;
    /// Kotlin `startFreeTrial`
    fn start_free_trial(&self) -> Result<LicenseSnapshot, BridgeError>;
    /// Kotlin `startScan`
    fn start_scan(&self) -> Result<(), BridgeError>;
    /// Kotlin `startScanWith`
    fn start_scan_with(&self, arg0: bool, arg1: i32, arg2: bool) -> Result<(), BridgeError>;
    /// Kotlin `status`
    fn status(&self) -> Result<PlaybackSnapshot, BridgeError>;
    /// Kotlin `stop`
    fn stop(&self) -> Result<(), BridgeError>;
    /// Kotlin `supportsComments`
    fn supports_comments(&self, arg0: String) -> Result<bool, BridgeError>;
    /// Kotlin `supportsCreatePlaylist`
    fn supports_create_playlist(&self, arg0: String) -> Result<bool, BridgeError>;
    /// Kotlin `supportsDeletePlaylist`
    fn supports_delete_playlist(&self, arg0: String) -> Result<bool, BridgeError>;
    /// Kotlin `supportsPhoneLogin`
    fn supports_phone_login(&self, arg0: String) -> Result<bool, BridgeError>;
    /// Kotlin `supportsPlaylistMutations`
    fn supports_playlist_mutations(&self, arg0: String) -> Result<bool, BridgeError>;
    /// Kotlin `switchCurrentLyricsSource`
    fn switch_current_lyrics_source(&self, arg0: String, arg1: i32) -> Result<LyricsSourceInfo, BridgeError>;
    /// Kotlin `switchProvider`
    fn switch_provider(&self, arg0: String) -> Result<bool, BridgeError>;
    /// Kotlin `syncLicensePolicy`
    fn sync_license_policy(&self) -> Result<LicenseSnapshot, BridgeError>;
    /// Kotlin `text`
    fn text(&self, arg0: String, arg1: String) -> Result<String, BridgeError>;
    /// Kotlin `track`
    fn track(&self, arg0: i64) -> Result<LibraryTrack, BridgeError>;
    /// Kotlin `trackCommentReplies`
    fn track_comment_replies(&self, arg0: String, arg1: String, arg2: String, arg3: i32, arg4: i32, arg5: String) -> Result<TrackCommentPage, BridgeError>;
    /// Kotlin `trackComments`
    fn track_comments(&self, arg0: String, arg1: String, arg2: String, arg3: i32, arg4: i32, arg5: String) -> Result<TrackCommentPage, BridgeError>;
    /// Kotlin `tracks`
    fn tracks(&self) -> Result<Vec<LibraryTrack>, BridgeError>;
    /// Kotlin `trimMemory`
    fn trim_memory(&self) -> Result<(), BridgeError>;
    /// Kotlin `updatePlaylistTracks`
    fn update_playlist_tracks(&self, arg0: String, arg1: String, arg2: Vec<LibraryTrack>, arg3: bool) -> Result<(), BridgeError>;
    /// Kotlin `updateSnapshot`
    fn update_snapshot(&self) -> Result<UpdateSnapshot, BridgeError>;
    /// Kotlin `verifyLicenseOnline`
    fn verify_license_online(&self) -> Result<LicenseSnapshot, BridgeError>;
    /// Kotlin `version`
    fn version(&self) -> Result<String, BridgeError>;
    /// Kotlin `volume`
    fn volume(&self) -> Result<f32, BridgeError>;
}

/// `WallBoardInterface` in v0.1.5 (15 methods, stateful, no Result).
pub trait WallBoard: Send + 'static {
    fn begin_flip(&mut self, arg0: f32, arg1: f32, arg2: f64);
    fn begin_wave(&mut self, arg0: f64);
    fn clear_shift(&mut self);
    fn frame(&mut self, arg0: f64) -> bool;
    fn hit(&mut self, arg0: f32, arg1: f32, arg2: i32) -> i32;
    fn pan_x(&mut self) -> f32;
    fn pan_y(&mut self) -> f32;
    fn placed(&mut self, arg0: i32, arg1: f64, arg2: bool) -> Vec<PlacedTile>;
    fn pointer_down(&mut self, arg0: f32, arg1: f32, arg2: f64);
    fn pointer_move(&mut self, arg0: f32, arg1: f32, arg2: f64) -> bool;
    fn pointer_up(&mut self, arg0: f64) -> PointerEnd;
    fn pose(&mut self, arg0: f32, arg1: f32, arg2: f32, arg3: f32, arg4: f64, arg5: bool) -> WallPose;
    fn resize(&mut self, arg0: f32, arg1: f32);
    fn shift_running(&mut self, arg0: f64) -> bool;
    fn tiles(&mut self, arg0: i32) -> Vec<WallTile>;
}
