"""Verify packaged defaults, native settings, and WebUI reset values agree."""
import pathlib
import re
import tomllib

root = pathlib.Path(__file__).resolve().parents[1]
cfg = tomllib.loads((root / "packaging/ksu-module/config.toml").read_text())
bridge = (root / "packaging/ksu-module/webroot/js/bridge.js").read_text()
html = (root / "packaging/ksu-module/webroot/index.html").read_text()
rust = (root / "bootvine-android/src/android_config.rs").read_text()
java = (root / "android-surface-host/src/bootvine/SurfaceHost.java").read_text()
settings = [
    ("columns", "Columns", cfg["display"]["columns"], 52),
    ("line_height_percent", "LineHeight", cfg["display"]["line-height-percent"], 112),
    ("fps", "Fps", cfg["android"]["fps"], 30),
    ("preview_speed", "PreviewSpeed", cfg["android"]["preview-speed"], 1.0),
    ("keep_finished_ms", "KeepFinished", int(cfg["timing"]["keep-finished-units-for"].removesuffix("ms")), 4000),
    ("keep_final_ms", "KeepFinal", int(cfg["timing"]["keep-final-frame-for"].removesuffix("s")) * 1000, 5000),
]
for key, element, actual, expected in settings:
    assert actual == expected, (key, actual, expected)
    assert float(re.search(r"\b" + key + r":\s*([0-9.]+)", bridge)[1]) == expected, key
    assert float(re.search(r'id="cfg' + element + r'"[^>]*value="([0-9.]+)"', html)[1]) == expected, element
for key, expected in [("columns", 52), ("line_height_percent", 112), ("fps", 30), ("preview_speed", 1.0)]:
    assert float(re.search(r"\b" + key + r":\s*([0-9.]+),", rust)[1]) == expected, key
assert "DEFAULT_TARGET_COLUMNS = 52" in java
assert "lineHeightPercent = 112" in java
assert "updateJson=" not in (root / "packaging/ksu-module/module.prop").read_text()
assert (root / "packaging/ksu-module/webroot/js/boot-report.js").is_file()
assert (root / "packaging/ksu-module/webroot/js/tui-simulator.js").is_file()
print("Fork defaults, WebUI assets and update isolation verified")
