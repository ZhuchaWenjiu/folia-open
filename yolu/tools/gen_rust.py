"""Generate yolu-core Rust skeleton (types.rs / bridge.rs / mock.rs) from dex-extracted api.json."""
import json, re, sys, os

API = json.load(open(os.path.join(os.path.dirname(__file__), 'api.json')))
OUT = sys.argv[1] if len(sys.argv) > 1 else '../../yolu/crates/yolu-core/src'

ENUMS = {
    'TransportState': ['Idle', 'Playing', 'Paused', 'Ended', 'Failed'],
    'RepeatMode': ['Off', 'One', 'All', 'Shuffle'],
    'ScanPhase': ['Idle', 'Running', 'Done', 'Failed'],
    'LoginPhase': ['Idle', 'Loading', 'Scanned', 'Waiting', 'Confirmed', 'Expired', 'Failed'],
    'PhoneCodePhase': ['Sent', 'Captcha', 'TooFrequent', 'Failed'],
    'SessionPhase': ['Resolving', 'SignedIn', 'SignedOut'],
    'LicenseState': ['Unactivated', 'Active', 'Expired', 'NeedsOnline', 'Revoked'],
    'UpdatePhase': ['Idle', 'Checking', 'Available', 'Downloading', 'Ready', 'UpToDate', 'Error'],
    'UpdateChannel': ['Stable', 'Beta'],
    'UpdateSource': ['Official', 'Github'],
    'DownloadPhase': ['Queued', 'Downloading', 'Completed', 'Failed', 'Cancelled'],
    'PrefetchMode': ['Off', 'Metered', 'Full'],
    'PlaybackIssue': ['SubscriptionRequired', 'CustomSourceUnavailable'],
    'CoverLookup': None,   # data-carrying, handled manually below
    'PointerEnd': None,
}

SKIP_RECORDS = {'AndroidSystemCleanable', 'AndroidSystemCleaner', 'WallBoard', 'YoluBridge'}

RECORD_LIST_FIELDS = {
    ('BeatMapSnapshot', 'beats'): 'f64', ('BeatMapSnapshot', 'downbeats'): 'f64',
    ('CadenceLineRecord', 'words'): 'CadenceWordRecord',
    ('CollectionPage', 'artists'): 'ExploreArtist', ('CollectionPage', 'tracks'): 'LibraryTrack',
    ('CustomSourceItem', 'platforms'): 'String', ('CustomSourcesSnapshot', 'items'): 'CustomSourceItem',
    ('DiagnosticLogStats', 'recentLines'): 'String', ('ExploreCard', 'artists'): 'ExploreArtist',
    ('HomeSnapshot', 'cards'): 'CollectionCard', ('HomeSnapshot', 'explore'): 'ExploreCard',
    ('LyricLine', 'words'): 'LyricWord', ('LyricSnapshot', 'lines'): 'LyricLine',
    ('MonetTickerLine', 'wordEnds'): 'i64', ('MonetTickerLine', 'wordTimes'): 'i64',
    ('SearchSnapshot', 'alternatives'): 'String', ('SearchSnapshot', 'tracks'): 'LibraryTrack',
    ('TrackComment', 'images'): 'TrackCommentImage', ('TrackCommentPage', 'items'): 'TrackComment',
}

METHOD_LIST = {
    ('analyze_ai_cadence_lyrics', 1): 'LyricLine', ('analyze_ai_cadence_lyrics', 'ret'): 'CadenceLineRecord',
    ('append_to_queue', 0): 'LibraryTrack', ('audio_spectrum', 'ret'): 'f32',
    ('current_chorus_ranges', 'ret'): 'ChorusSegment', ('current_lyrics_lines', 'ret'): 'LyricLine',
    ('current_section_markers', 'ret'): 'f64', ('current_song_sections', 'ret'): 'SongSectionRecord',
    ('download_tasks', 'ret'): 'DownloadTask', ('enqueue_next', 0): 'LibraryTrack',
    ('explore_tracks', 'ret'): 'ExploreCard', ('liked_song_ids', 'ret'): 'String',
    ('monet_landscape_layout', 'ret'): 'f32', ('monet_ticker_bounds', 'ret'): 'f32',
    ('monet_ticker_lines', 'ret'): 'MonetTickerLine', ('music_folders', 'ret'): 'String',
    ('owned_playlists', 'ret'): 'CollectionCard', ('personal_fm', 'ret'): 'LibraryTrack',
    ('platforms', 'ret'): 'PlatformInfo', ('play_history', 'ret'): 'LibraryTrack',
    ('probe_current_track_qualities', 'ret'): 'QualityProbeItem', ('queue', 'ret'): 'LibraryTrack',
    ('recorder_packages', 'ret'): 'String', ('request_covers', 0): 'CoverAsk',
    ('seed_bundled_sources', 0): 'String', ('set_recording_sources', 0): 'String',
    ('set_recording_sources', 1): 'String', ('signed_in_accounts', 'ret'): 'AccountSummary',
    ('tracks', 'ret'): 'LibraryTrack', ('update_playlist_tracks', 2): 'LibraryTrack',
    ('placed', 'ret'): 'PlacedTile', ('tiles', 'ret'): 'WallTile', ('play_tracks', 0): 'LibraryTrack',
}

SCALARS = {'V': '()', 'Z': 'bool', 'B': 'i8', 'S': 'i16', 'I': 'i32', 'J': 'i64', 'F': 'f32', 'D': 'f64',
           'Ljava/lang/String;': 'String', '[B': 'Vec<u8>', 'Lnw2;': 'u32'}


def snake(name):
    name = name.split('-')[0]
    s = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', name)
    s = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', s)
    return s.lower()


def rust_type(desc, elem=None):
    if desc in SCALARS:
        return SCALARS[desc]
    if desc == 'Ljava/util/List;':
        assert elem, 'list element unknown'
        return f'Vec<{elem}>'
    if desc.startswith('Lio/github/techuouo520/folia/bridge/'):
        name = desc.split('/')[-1][:-1]
        if name == 'MonetMaskFilter':
            return 'std::sync::Arc<dyn MonetMaskFilter>'
        return name
    raise KeyError(desc)


def pascal(s):
    return s[0].upper() + s[1:]


# ---------------- types.rs ----------------
types = ['// Generated from folia-v0.1.5 classes.dex (uniffi metadata, field names and types).',
         '// Do not edit by hand; regenerate with baseline/apk/gen_rust.py.', '',
         '#![allow(clippy::all)]', '',
         'use serde::{Deserialize, Serialize};', '']

for name, variants in ENUMS.items():
    if variants is None:
        continue
    types.append('#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]')
    types.append(f'pub enum {name} {{')
    for i, v in enumerate(variants):
        types.append(f'    {"#[default]" if i == 0 else ""}'.rstrip())
        types.append(f'    {v},')
    types.append('}')
    types.append('')

types += [
    '/// Data-carrying enum (Kotlin sealed class `CoverLookup`).',
    '#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]',
    'pub enum CoverLookup {',
    '    #[default]',
    '    Pending,',
    '    Ready { bytes: Vec<u8> },',
    '    Missing,',
    '}',
    '',
    '/// Data-carrying enum (Kotlin sealed class `PointerEnd`).',
    '#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]',
    'pub enum PointerEnd {',
    '    #[default]',
    '    None,',
    '    Click { x: f32, y: f32 },',
    '    Drag,',
    '}',
    '',
]

types += [
    '/// Callback interface `MonetMaskFilter` (v0.1.5: single method `blur`).',
    'pub trait MonetMaskFilter: Send + Sync + \'static {',
    '    fn blur(&self, pixels: Vec<u8>, width: i32, height: i32, radius: f32) -> MonetFilteredMask;',
    '}',
    '',
]

for rname, fields in API['records'].items():
    if rname in SKIP_RECORDS:
        continue
    types.append('#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]')
    types.append(f'pub struct {rname} {{')
    for f in fields:
        elem = RECORD_LIST_FIELDS.get((rname, f['name']))
        types.append(f'    pub {snake(f["name"])}: {rust_type(f["type"], elem)},')
    types.append('}')
    types.append('')

os.makedirs(OUT, exist_ok=True)
open(os.path.join(OUT, 'types.rs'), 'w', encoding='utf-8').write('\n'.join(types))

# ---------------- bridge.rs ----------------
bridge = ['// Generated from folia-v0.1.5 libyolu_core.so uniffi symbols + classes.dex descriptors.',
          '// Do not edit by hand; regenerate with baseline/apk/gen_rust.py.', '',
          '#![allow(clippy::all)]', '',
          'use crate::error::BridgeError;',
          'use crate::types::*;', '',
          '/// `YoluBridgeInterface` in v0.1.5 (185 methods, all synchronous over UniFFI).',
          'pub trait YoluBridge: Send + Sync + \'static {']

mock = ['// Generated default implementations + demo data for the UI prototype.',
        '// Do not edit by hand; regenerate with baseline/apk/gen_rust.py.', '',
        '#![allow(clippy::all, unused_variables)]', '',
        'use crate::bridge::{WallBoard, YoluBridge};',
        'use crate::error::BridgeError;',
        'use crate::types::*;', '',
        'pub struct MockBridge {',
        '    pub tracks: Vec<LibraryTrack>,',
        '    pub playback: std::sync::Mutex<PlaybackSnapshot>,',
        '    pub home: HomeSnapshot,',
        '    pub lyrics: LyricSnapshot,',
        '    pub platforms: Vec<PlatformInfo>,',
        '    pub sources: CustomSourcesSnapshot,',
        '    pub ai: AiSnapshot,',
        '    pub scan: ScanSnapshot,',
        '    pub session: SessionSnapshot,',
        '    pub license: LicenseSnapshot,',
        '    pub spectrum: Vec<f32>,',
        '}', '',
        'impl MockBridge {', '    pub fn demo() -> Self {', '        Self {',
        '            tracks: demo_tracks(),',
        '            playback: std::sync::Mutex::new(demo_playback()),',
        '            home: demo_home(),',
        '            lyrics: demo_lyrics(),',
        '            platforms: demo_platforms(),',
        '            sources: demo_sources(),',
        '            ai: demo_ai(),',
        '            scan: ScanSnapshot::default(),',
        '            session: SessionSnapshot::default(),',
        '            license: LicenseSnapshot { state: LicenseState::Active, plan: "Free trial".into(), ..Default::default() },',
        '            spectrum: demo_spectrum(),',
        '        }', '    }', '}', '',
        'impl YoluBridge for MockBridge {']

OVERRIDES = {
    'version': 'Ok("0.1.5".into())',
    'tracks': 'Ok(self.tracks.clone())',
    'status': 'Ok(self.playback.lock().unwrap().clone())',
    'home_snapshot': 'Ok(self.home.clone())',
    'lyrics': 'Ok(self.lyrics.clone())',
    'current_lyrics_lines': 'Ok(self.lyrics.lines.clone())',
    'audio_spectrum': 'Ok(self.spectrum.clone())',
    'platforms': 'Ok(self.platforms.clone())',
    'custom_sources_snapshot': 'Ok(self.sources.clone())',
    'ai_status': 'Ok(self.ai.clone())',
    'scan_snapshot': 'Ok(self.scan.clone())',
    'session_snapshot': 'Ok(self.session.clone())',
    'queue': 'Ok(self.tracks.clone())',
    'music_folders': 'Ok(vec!["/storage/emulated/0/Music".into()])',
    'home_tab': 'Ok("explore".into())',
    'dark_theme': 'Ok(true)',
    'volume': 'Ok(self.playback.lock().unwrap().volume)',
    'play_index': 'let mut p = self.playback.lock().unwrap(); if let Some(t) = self.tracks.get(arg0 as usize) { *p = PlaybackSnapshot { title: t.title.clone(), artist: t.artist.clone(), album: t.album.clone(), duration_seconds: t.duration_seconds, state: TransportState::Playing, queue_index: arg0, queue_length: self.tracks.len() as i32, has_next: (arg0 as usize + 1) < self.tracks.len(), has_previous: arg0 > 0, ..p.clone() }; } Ok(())',
    'play': 'self.playback.lock().unwrap().state = TransportState::Playing; Ok(())',
    'pause': 'self.playback.lock().unwrap().state = TransportState::Paused; Ok(())',
    'stop': 'self.playback.lock().unwrap().state = TransportState::Idle; Ok(())',
    'next': 'let mut p = self.playback.lock().unwrap(); let last = p.queue_length.saturating_sub(1); let n = (p.queue_index + 1).min(last.max(0)); p.queue_index = n; if let Some(t) = self.tracks.get(n as usize) { p.title = t.title.clone(); p.artist = t.artist.clone(); p.duration_seconds = t.duration_seconds; p.position_seconds = 0.0; p.has_next = (n as usize + 1) < self.tracks.len(); p.has_previous = n > 0; } Ok(())',
    'previous': 'let mut p = self.playback.lock().unwrap(); let n = (p.queue_index - 1).max(0); p.queue_index = n; if let Some(t) = self.tracks.get(n as usize) { p.title = t.title.clone(); p.artist = t.artist.clone(); p.duration_seconds = t.duration_seconds; p.position_seconds = 0.0; p.has_next = (n as usize + 1) < self.tracks.len(); p.has_previous = n > 0; } Ok(())',
    'seek': 'self.playback.lock().unwrap().position_seconds = arg0; Ok(())',
    'cycle_repeat': 'let mut p = self.playback.lock().unwrap(); p.repeat_mode = match p.repeat_mode { RepeatMode::Off => RepeatMode::One, RepeatMode::One => RepeatMode::All, RepeatMode::All => RepeatMode::Shuffle, RepeatMode::Shuffle => RepeatMode::Off }; Ok(p.repeat_mode)',
    'set_volume': 'self.playback.lock().unwrap().volume = arg0; Ok(())',
    'set_repeat': 'self.playback.lock().unwrap().repeat_mode = arg0; Ok(())',
}

seen = set()
for m in API['objects']['YoluBridgeInterface']:
    raw = m['name']
    rname = raw.split('-')[0]
    rn = snake(rname)
    params = []
    for i, p in enumerate(m['params']):
        elem = METHOD_LIST.get((rn, i))
        params.append(f'arg{i}: {rust_type(p, elem)}')
    ret = rust_type(m['ret'], METHOD_LIST.get((rn, 'ret')))
    sig_params = ', '.join((['&self'] + params))
    bridge.append(f'    /// Kotlin `{rname}`')
    bridge.append(f'    fn {rn}({sig_params}) -> Result<{ret}, BridgeError>;')
    if rn in OVERRIDES:
        body = OVERRIDES[rn]
    elif ret == '()':
        body = 'Ok(())'
    elif ret.startswith('Vec<'):
        body = 'Ok(Vec::new())'
    else:
        body = f'Ok({ret}::default())'
    mock.append(f'    fn {rn}(&self, ' + ', '.join(f'arg{i}: {rust_type(p, METHOD_LIST.get((rn, i)))}' for i, p in enumerate(m['params'])) + f') -> Result<{ret}, BridgeError> {{ {body} }}' if m['params'] else
                f'    fn {rn}(&self) -> Result<{ret}, BridgeError> {{ {body} }}')

bridge.append('}')
bridge.append('')
bridge.append('/// `WallBoardInterface` in v0.1.5 (15 methods, stateful, no Result).')
bridge.append('pub trait WallBoard: Send + \'static {')
for m in API['objects']['WallBoardInterface']:
    rn = snake(m['name'])
    params = []
    for i, p in enumerate(m['params']):
        elem = METHOD_LIST.get((rn, i))
        params.append(f'arg{i}: {rust_type(p, elem)}')
    ret = rust_type(m['ret'], METHOD_LIST.get((rn, 'ret')))
    suffix = '' if ret == '()' else f' -> {ret}'
    bridge.append(f'    fn {rn}(&mut self, {", ".join(params)}){suffix};' if params else f'    fn {rn}(&mut self){suffix};')
bridge.append('}')
bridge.append('')

open(os.path.join(OUT, 'bridge.rs'), 'w', encoding='utf-8').write('\n'.join(bridge))

mock.append('}')
mock.append('')
mock.append('/// Trivial in-memory WallBoard so the UI can drive the cover-wall prototype.')
mock.append('pub struct MockWallBoard {')
mock.append('    pub pose: WallPose,')
mock.append('}')
mock.append('')
mock.append('impl Default for MockWallBoard {')
mock.append('    fn default() -> Self { Self { pose: WallPose::default() } }')
mock.append('}')
mock.append('')
mock.append('impl WallBoard for MockWallBoard {')
for m in API['objects']['WallBoardInterface']:
    rn = snake(m['name'])
    ps = ', '.join(f'arg{i}: {rust_type(p, METHOD_LIST.get((rn, i)))}' for i, p in enumerate(m['params']))
    ret = rust_type(m['ret'], METHOD_LIST.get((rn, 'ret')))
    if rn == 'pose':
        body = 'self.pose.clone()'
    elif ret == '()':
        body = '()'
    elif ret == 'bool':
        body = 'false'
    elif ret in ('i32', 'f32', 'f64'):
        body = 'Default::default()'
    else:
        body = 'Default::default()'
    sig = f'&mut self, {ps}' if ps else '&mut self'
    silence = ('let _ = (' + ', '.join(f'&arg{i}' for i in range(len(m['params']))) + ');') if m['params'] else ''
    if ret == '()':
        mock.append(f'    fn {rn}({sig}) {{ {silence} }}')
    else:
        mock.append(f'    fn {rn}({sig}) -> {ret} {{ {silence} {body} }}')
mock.append('}')
mock.append('')

# demo data appended from a separate hand-written template file
demo_path = os.path.join(os.path.dirname(__file__), 'mock_demo.rs.in')
if os.path.exists(demo_path):
    mock.append(open(demo_path, encoding='utf-8').read())
open(os.path.join(OUT, 'mock.rs'), 'w', encoding='utf-8').write('\n'.join(mock))

print('types.rs', len(types), 'lines; bridge.rs', len(bridge), 'lines; mock.rs', len(mock), 'lines')
print('yolubridge methods:', len(API['objects']['YoluBridgeInterface']), 'wallboard:', len(API['objects']['WallBoardInterface']))
