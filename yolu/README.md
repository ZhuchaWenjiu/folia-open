# yolu — folia v0.1.5 的 Rust 重写骨架

目标：行为与画面尽量贴近 `folia-v0.1.5-android-arm64.apk`（Yolu / 悠律 0.1.5）。
基线数据在 `docs/`（`v0.1.5-baseline.md`、`v0.1.5-screen-spec.md`）与 `tools/api.json`。
CI：`.github/workflows/yolu-ci.yml`（push 到 `yolu-rust` 或改动 `yolu/**` 时触发，`cargo check` + `cargo build -p yolu-ui`，成功后上传 `yolu-ui-linux-x64` 产物）。当前状态：**CI 全绿**（Rust 1.99.1，iced 0.14.0）。

## 结构

```
yolu/
  Cargo.toml                 workspace
  crates/yolu-core/          桥接契约（由 APK 自动生成）
    src/types.rs             50 records + 15 enums（字段名/类型来自 v0.1.5 classes.dex）
    src/bridge.rs            YoluBridge trait（185 方法）+ WallBoard trait（15 方法）
    src/error.rs             BridgeError（对应 Kotlin BridgeException 各子类）
    src/mock.rs              MockBridge / MockWallBoard：全量默认实现 + 录屏同款演示数据
  crates/yolu-ui/            iced 0.14 原型（桌面预览，非 Android 工程）
    src/main.rs              iced::application(boot, update, view) + 60ms 定时器
    src/theme.rs             从录屏取色的深色调色板（#0A0A0C / #17171A / #FF8A8A …）
    src/app.rs               App 状态 + Message + tick（播放推进、歌词高亮、频谱）
    src/views/home.rs        首页「发现」tab：推荐歌单 / 多元旋律之旅 / 新歌新碟 / 雷达 / 场景 / 视频合辑
    src/views/lyrics.rs      莫奈歌词页：逐字高亮大字 + 次行灰字 + 底部粉色波形
    src/views/mini_player.rs 底部常驻迷你播放条（封面 / 标题 / 进度 / 三键 / 高品质·网易云）
    src/views/mod.rs         root 布局与通用组件（胶囊按钮、圆形按钮、占位封面）
```

## 代码怎么来的

`yolu-core` 的 `types.rs` / `bridge.rs` / `mock.rs` 全部由 `tools/gen_rust.py` 生成：

- 方法名：`libyolu_core.so` 的 uniffi 导出符号（`uniffi_yolu_core_fn_method_yolubridge_*`）
- 方法签名：`classes.dex` 里 `YoluBridgeInterface` / `WallBoardInterface` 的 proto（参数、返回类型）
- 记录字段：`classes.dex` 里各 data class 的字段名与 getter 返回类型
- 枚举值：`classes.dex` 里各 enum 的静态常量名

重新生成：

```bash
cd yolu/tools
unzip -o -j ../../../folia-v0.1.5-android-arm64.apk classes.dex -d .
python3 dex_api.py classes.dex api.json
python3 gen_rust.py ../crates/yolu-core/src
```

## 需要知道的不确定点

- **类型推断**：`List` 的泛型元素在 dex 描述符里丢失，是按方法名/字段名推断的（见 `gen_rust.py` 的 `METHOD_LIST` / `RECORD_LIST_FIELDS`）；`Lnw2` 是 Kotlin `UInt` 值类，按 `u32` 处理；`discNo` / `trackNo` 可能实际为可空。接真桥接时要对照 uniffi 元数据校正。
- **参数名**：dex 不保留参数名，生成的是 `arg0..`。
- **BridgeError 变体**：按 Kotlin `BridgeException` 子类名还原（Directory / Library / Online / Playback / Settings / Translation …）。
- **编译验证走 CI**：开发机没有 Rust 工具链，`cargo check` / `cargo build` 由 GitHub Actions（`yolu-ci`）执行，当前 0 错误（少量 unused 警告）。
- **画面**：封面用占位色块（未接图片解码），字体用默认字体（录屏的衬线歌词字形未复刻），无自定义滚动条样式。

## 跑起来

需要 Rust 1.85+（iced 0.14）：

```bash
cd yolu
cargo run -p yolu-ui
```

Android 目标需要 NDK + `cargo-ndk` + `aarch64-linux-android` 目标，并把 `yolu-ui` 换成 `iced` 的 android 后端（`android-activity` / `winit`）或保留极薄 JNI 壳，这部分还没做。

## 当前原型覆盖

- ✅ 首页发现 tab 六个分区 + 我的 tab 占位 + 顶部栏 + 分页胶囊
- ✅ 迷你播放条：播放/暂停、上一首/下一首、±10s、进度条、队列计数、点击封面进歌词页
- ✅ 莫奈歌词页：逐字高亮、上下行、频谱波形（随播放律动）、时间/高品质/平台标签
- ⬜ 授权引导页（`LicenseSnapshot` / `start_free_trial` / `activate_license`）
- ⬜ 账户页（`platforms` / `session_snapshot`）、本地空态、扫描
- ⬜ 设置页 8 分类（播放/音源/歌词/AI 增强等）
- ⬜ 歌单封面墙详情、评论、下载、更新、空间封面墙（`WallBoard`）
- ⬜ 真实桥接（UniFFI/JNI 替换 `MockBridge`）、音频解码输出、封面解码

## 下一步

1. 装好 Rust 工具链后 `cargo check` 收敛编译错误，再接 `image` 解码封面与真实字体；
2. 按 `v0.1.5-screen-spec.md` 第 5 节补采的截图，逐页加视图：授权页 → 账户页 → 设置页 → 歌单详情；
3. `MockBridge` 保持与 `YoluBridge` 同签名，后续用 UniFFI 生成的桥接实现直接替换，不改 UI 层。
