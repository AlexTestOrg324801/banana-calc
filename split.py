#!/usr/bin/env python3
"""One-shot refactor: split banana-calc main.rs into modules.

Cuts known line ranges into module files, converts top-level items to pub,
struct fields to pub, and impl methods to pub fn. Skips `mod tests` bodies.
"""
import re, sys

SRC = "/tmp/main.rs.pre-split.bak"
lines = open(SRC).read().split("\n")
if lines and lines[-1] == "":
    lines.pop()  # trailing newline artifact

def seg(a, b):
    """1-indexed inclusive."""
    return lines[a - 1 : b]

FIELD_RE = re.compile(r"^(    )(?!pub )([a-z_]\w*)(: .*)$")
TOP_RE = re.compile(r"^(struct|enum|fn|const|static) ")
IMPL_FN_RE = re.compile(r"^(    )(pub )?fn ")

def convert(seg_lines, skip_tests=False):
    out = []
    in_struct = False
    struct_depth = 0
    in_impl = False
    trait_impl = False
    impl_depth = 0
    in_tests = False
    tests_depth = 0
    for ln in seg_lines:
        if skip_tests and in_tests:
            tests_depth += ln.count("{") - ln.count("}")
            out.append(ln)
            if tests_depth <= 0 and ln.count("{") == 0 and ln.strip() == "}":
                in_tests = False
            continue
        if skip_tests and ln.startswith("#[cfg(test)]"):
            in_tests = True
            tests_depth = 0
            out.append(ln)
            continue
        if in_struct:
            m = FIELD_RE.match(ln)
            if m:
                ln = m.group(1) + "pub " + m.group(2) + m.group(3)
            struct_depth += ln.count("{") - ln.count("}")
            if struct_depth <= 0:
                in_struct = False
            out.append(ln)
            continue
        if in_impl:
            m = IMPL_FN_RE.match(ln)
            if m and not trait_impl:
                ln = m.group(1) + "pub fn " + ln.split("fn ", 1)[1]
            impl_depth += ln.count("{") - ln.count("}")
            if impl_depth <= 0:
                in_impl = False
            out.append(ln)
            continue
        if TOP_RE.match(ln):
            kw = ln.split(" ", 1)[0]
            if kw in ("struct", "enum"):
                ln = "pub " + ln
            elif kw in ("fn", "const", "static"):
                ln = "pub " + ln
            if ln.startswith("pub struct"):
                in_struct = True
                struct_depth = ln.count("{") - ln.count("}")
                if struct_depth <= 0:
                    in_struct = False  # tuple struct / one-liner
            if ln.startswith("impl "):
                pass
        if ln.startswith("impl "):
            in_impl = True
            trait_impl = " for " in ln
            impl_depth = ln.count("{") - ln.count("}")
            if impl_depth <= 0:
                in_impl = False
        out.append(ln)
    return out

EGUI_FULL = "use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, Vec2};\n"
EGUIbasic = "use eframe::egui::{self, Color32, Stroke};\n"

modules = {}

modules["colors.rs"] = """// Shared banana palette + banana-unit conversion constants.
use eframe::egui::Color32;

""" + "\n".join(convert(seg(11, 13) + seg(133, 139) + seg(147, 148))) + "\n"

modules["audio.rs"] = """// Audio: monkey keypress sound, slide whistle, espeak announcer + pet voice.
// No audio deps: everything shells out to aplay/pw-play/espeak-ng.
use crate::app::fmt;
use crate::data::{CITY, Quote, Weather};

""" + "\n".join(convert(seg(4, 9) + seg(15, 129) + seg(333, 487) + seg(2185, 2218))) + "\n"

modules["data.rs"] = """// Live stock feed (Yahoo chart API via curl -4) + weather (Open-Meteo).
""" + "\n".join(convert(seg(170, 331))) + "\n"

modules["fx.rs"] = """// Banana rain (B B B), peel mode (hold =), facts, and color lerp.
use crate::colors::*;
use eframe::egui::{self, Color32, FontFamily, FontId, Stroke};

""" + "\n".join(convert(seg(150, 168) + seg(489, 630) + seg(1115, 1206))) + "\n"

modules["pet.rs"] = """// The tamagotchi banana pet: state machine, mood, and face painting.
use crate::colors::*;
use crate::fx::lerp_color;
use eframe::egui::{self, Color32, Stroke};
use serde::{Deserialize, Serialize};

""" + "\n".join(convert(seg(2220, 2448))) + "\n"

modules["pile.rs"] = """// Physics banana pile: gravity, bouncing, grab/drag/fling.
use crate::colors::*;
use eframe::egui::{self, Color32, Stroke};

""" + "\n".join(convert(seg(2450, 2694))) + "\n"

modules["achv.rs"] = """// Achievement system: running stats, fixed predicates, toast queue.
use serde::{Deserialize, Serialize};

""" + "\n".join(convert(seg(2696, 2814))) + "\n"

APP_HEADER = """// Banana Calc application: calculator state, input handling, and the UI.
use crate::achv::*;
use crate::audio::*;
use crate::colors::*;
use crate::data::*;
use crate::fx::*;
use crate::pet::*;
use crate::pile::*;
use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, Vec2};
use serde::{Deserialize, Serialize};

"""
app_body = convert(seg(632, 1075) + seg(143, 146) + seg(1077, 1113) + seg(1208, 2179) + seg(2816, 2875))
tests = convert(seg(2877, 3364), skip_tests=True)
# Inject crate-wide imports into the tests module.
tests = [
    ln.replace("    use super::*;", "    use super::*;\n    use crate::achv::*;\n    use crate::audio::*;\n    use crate::colors::*;\n    use crate::data::*;\n    use crate::fx::*;\n    use crate::pet::*;\n    use crate::pile::*;\n    use eframe::egui::Color32;")
    if ln.strip() == "use super::*;" else ln
    for ln in tests
]
modules["app.rs"] = APP_HEADER + "\n".join(app_body) + "\n\n" + "\n".join(tests) + "\n"

modules["main.rs"] = """// Banana Calc - a banana-themed calculator.
// The calculator itself lives in app.rs; everything else in focused modules.
mod achv;
mod app;
mod audio;
mod colors;
mod data;
mod fx;
mod pet;
mod pile;

use eframe::egui;
use std::sync::Arc;

""" + "\n".join(
    ln.replace("spawn_fetcher(tx)", "data::spawn_fetcher(tx)")
      .replace("let mut app = BananaCalc::default();", "let mut app = app::BananaCalc::default();")
    for ln in seg(3366, 3413)
) + "\n"

for name, content in modules.items():
    path = "src/" + name
    with open(path, "w") as f:
        f.write(content)
    print(f"wrote {path}: {len(content.splitlines())} lines")

# Overwrite the real main.rs last.
with open("src/main.rs", "w") as f:
    f.write(modules["main.rs"])
print(f"wrote src/main.rs: {len(modules['main.rs'].splitlines())} lines")
