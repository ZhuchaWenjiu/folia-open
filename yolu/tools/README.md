# tools

Scripts that regenerate `crates/yolu-core/src/{types,bridge,mock}.rs` from the v0.1.5 APK.
The APK itself is not committed here; put `classes.dex` next to these scripts first:

```bash
unzip -o -j folia-v0.1.5-android-arm64.apk classes.dex -d .
python3 dex_api.py classes.dex api.json
python3 gen_rust.py ../crates/yolu-core/src
```
