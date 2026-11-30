#!/usr/bin/env python3
"""Fail-closed experimental source integration; only supported source shape."""
from pathlib import Path
import argparse

ROOT = Path(__file__).resolve().parents[1]
MARKER = "// BOOTVINE_NATIVE_RENDERER"
ANCHOR = "    // We have no bootanimation file, so we use the stock android logo"
PRELOAD = "    findBootAnimationFile();"

def integrate(source: str) -> str:
    if MARKER in source:
        raise ValueError("already integrated")
    if source.count(ANCHOR) != 1 or source.count(PRELOAD) != 1:
        raise ValueError("unsupported AOSP source shape")
    if "bool BootAnimation::threadLoop()" not in source or "mDisplays.front()" not in source:
        raise ValueError("unsupported display lifecycle")
    # Keep the stock shutdown branch, but bypass ZIP preload for boot.
    source = source.replace(PRELOAD, "    if (!mShuttingDown) return false;\n" + PRELOAD, 1)
    start = source.index(ANCHOR)
    end = source.index("    mCallbacks->shutdown();", start)
    original = source[start:end]
    if "result = movie();" not in original:
        raise ValueError("unexpected animation dispatch")
    renderer = (ROOT / "native/renderer.inc").read_text()
    return source[:start] + MARKER + "\n    if (!mShuttingDown) {\n" + renderer + "\n    } else {\n" + original + "    }\n\n" + source[end:]

def main():
    p = argparse.ArgumentParser()
    p.add_argument("directory", type=Path)
    args = p.parse_args()
    target = args.directory / "BootAnimation.cpp"
    before = target.read_text()
    after = integrate(before)
    target.write_text(after)
    print("Experimental native boot renderer integrated; platform build required.")

if __name__ == "__main__":
    main()
