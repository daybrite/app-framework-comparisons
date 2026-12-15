"""Build the two indexes and the audit from the pinned AndroidX registry."""
from collections import Counter
from pathlib import Path
import argparse
import json
import re
import subprocess
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parent
UPSTREAM = ROOT / "JetpackCompose/upstream"
MAIN = ROOT / "JetpackCompose/app/src/main"
SHA = "59e7de54f22fdc8ca59857900c311a8906aad702"
B, C, P, M = "built_in", "composed", "partial", "missing"
STATUS = {B: "Built-in", C: "Composed", P: "Partial", M: "Missing"}

# Demo, implementation path, and the specific limit of that path. A missing
# control never displays a working but unrelated control as its equivalent.
def classify(group, name):
    def has(*words):
        return any(word in name for word in words)

    if group == "Adaptive":
        if has("ExtraPane"):
            return M, "No third pane with independent placement or levitation in the two-pane Day layout."
        return P, "The example changes pane layout with window width. It omits hinge placement and the AndroidX navigation stack."
    if group == "Badge":
        return C, "A dot and two count labels overlay star buttons. Placement uses app layout."
    if group in ("BottomAppBars", "TopAppBar"):
        if has("ExitAlways", "EnterAlways", "ExitUntil", "PreScrolled", "Reversed"):
            return M, "No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior."
        return C, "A pinned row combines title and actions. The app owns spacing, placement and overflow."
    if group == "BottomSheets":
        if has("Modal"):
            return P, "Half and large covers present a field and scrolling items. Detents, drag behavior and backdrop dismissal depend on the toolkit."
        return M, "No persistent sheet scaffold with draggable anchors and coordinated nested scrolling."
    if group == "Buttons":
        if name.endswith("ButtonWithIconSample") and name != "ButtonWithIconSample":
            return P, "Android sizes the pencil, label and pill with custom Day button content. UIKit uses its native button and symbol. These sizes are not built-in Day presets."
        if has("Animated", "Square", "Elevated", "Tonal", "Small", "Medium", "Large"):
            return P, "Native button with the nearest style or size. Day does not expose the matching Material shape, elevation or motion tokens."
        return B, "Native button with the sample’s label and optional icon. The reference tap has no side effect."
    if group == "ButtonGroups":
        if has("SingleSelect"):
            return B, "A segmented picker owns exclusive selection."
        return C, "Independent buttons share a row or column. No connected shape animation or automatic overflow."
    if group == "Card":
        return C, "A rounded container supplies fill, border, shadow and optional tap handling."
    if group == "Carousel":
        if has("Parallax", "Fading"):
            return M, "No matching per-item carousel transform or parallax grid."
        return P, "Swipe between the same images in a pager. It lacks Material keylines, resizing and partially visible neighbors."
    if group == "Checkboxes":
        if has("TriState"):
            return M, "A Day toggle binds a Boolean. It cannot represent the mixed state of a parent checkbox."
        if has("Rounded"):
            return P, "The toolkit controls stroke shape. UIKit uses a switch."
        return B, "Native Boolean toggle with checkbox style. Android shows a checkbox and UIKit shows a switch."
    if group == "Chips":
        return (P if has("Morphing", "Avatar", "Reflow", "Elevated") else C), "Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ."
    if group == "DatePickers":
        if has("Range"):
            return M, "No single calendar with two endpoints, range highlighting and range selection."
        if has("Input", "Selectable"):
            return P, "Native date selection supports min and max. No explicit text mode or arbitrary disabled-day predicate here."
        return B, "One date drives an inline calendar or the platform’s compact chooser."
    if group == "Dialogs":
        if has("Icon", "Basic"):
            return P, "The alert exposes a title, message and actions. Its native layout omits custom dialog content."
        return B, "Native alert with confirmation and cancellation."
    if group in ("ExtendedFloatingActionButton", "FloatingActionButtons", "FloatingActionButtonMenu"):
        return (P if has("Animated", "Menu") else C), "A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent."
    if group == "FloatingToolbars":
        return P, "An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow."
    if group in ("IconButtons", "ToggleButtons"):
        if has("Animated", "Elevated", "Tonal", "Small", "Medium", "Large", "Size", "Tinted"):
            return P, "Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit."
        return B, "A native button exposes a symbol, accessible title and optional selected state."
    if group == "Lists":
        return (P if has("LongClick", "Legacy", "Segmented") else C), "Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ."
    if group == "LoadingIndicators":
        return P, "A spinner or progress bar provides feedback. Material’s morphing polygon and container are absent."
    if group == "Menus":
        if has("MultiAutocomplete"):
            return M, "No token-aware multi-selection autocomplete in the standard picker."
        if has("Editable", "ScrollState", "Grouped"):
            return P, "Native menu or editable picker with toolkit-managed filtering, section layout and scroll position."
        return B, "Native menu, nested submenu or exposed picker."
    if group in ("NavigationBar", "NavigationRail", "NavigationDrawer", "NavigationSuiteScaffold"):
        return C, "App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures."
    if group == "ProgressIndicators":
        if has("Wavy", "IndeterminateLinear") or name.startswith("Circular"):
            return P, "Day has a determinate bar and an indeterminate spinner. This exact track style or shape is unavailable."
        return B, "Native progress bar or activity spinner."
    if group == "PullToRefreshIndicators":
        return (B if name == "PullToRefreshSample" else P), "Native pull gesture and refresh state. The platform owns the indicator and pull physics."
    if group == "RadioButtons":
        if name == "RadioButtonSample":
            return C, "Two icon buttons share an exclusive selection. They lack the native radio group role."
        return B, "An inline picker binds one selection. The platform chooses the indicator."
    if group == "ScrollField":
        return M, "No editable scroll field with snapping, overshoot and fling physics."
    if group == "SearchBars":
        return (B if has("Simple") else P), "Native search with the sample’s ten suggestions. The app supplies the results layout and does not reproduce Material scaffold motion."
    if group == "SegmentedButtons":
        if has("Multi"):
            return C, "Multiple selected buttons. The segmented picker itself binds one selection."
        return B, "A segmented picker binds a single selection."
    if group == "Sliders":
        if has("Range"):
            return M, "The range sets limits for one value. No two independently accessible thumbs or paired-value binding."
        if has("Vertical", "Custom", "Centered", "Icons"):
            return P, "The standard horizontal slider demonstrates one value. No equivalent custom track, centered origin or vertical axis."
        return B, "A native slider binds one value. The optional step snaps the value in Day."
    if group == "Snackbars":
        if has("Simple"):
            return B, "Day’s toast presents a short Material snackbar on Android and platform feedback on iOS."
        return P, "The app composes the message and any action. Day’s toast has no action, duration control or result queue."
    if group == "SplitButtons":
        return C, "Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state."
    if group == "Switches":
        return (P if has("Icon") else B), "The native switch binds a Boolean. Its thumb artwork belongs to the platform."
    if group == "Tabs":
        return (P if has("Fancy", "Scrolling", "Icon") else C), "A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ."
    if group == "TextFields":
        if has("Expressive", "Padding", "Error", "Supporting", "Prefix", "Transform", "Selection", "HideKeyboard"):
            return P, "The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ."
        return B, "Native editable field, secure field or multi-line editor."
    if group == "TimePickers":
        return (B if name == "TimePickerSample" else P), "Native time picker. Dial, keyboard and scrolling modes depend on the platform."
    if group == "Tooltips":
        return (B if name == "PlainTooltipSample" else P), "The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit."
    if group == "Transitions":
        return M, "No equivalent Material shared-axis or fade-through transition preset. Day supports lower-level animation."
    if group == "Typography":
        return P, "System text at several weights and sizes. The Material type scale and custom font are not reproduced."
    raise ValueError(group)


def inventory():
    components = (UPSTREAM / 'Components.kt').read_text()
    examples = (UPSTREAM / 'samples/Examples.kt').read_text()
    groups = re.findall(r'private val (\w+) =\s+Component\((.*?)\n    \)', components, re.S)
    order = re.findall(r'\b(\w+),', components.split('val Components =')[-1])
    assert len(order) == len(groups) == 42
    data = []
    for group in order:
        body = dict(groups)[group]
        title = re.search(r'name = "(.*?)"', body)[1]
        key = re.search(r'examples = (\w+)', body)[1]
        block = examples.split('val ' + key + ' =', 1)[1].split('\nval ', 1)[0]
        entries = []
        for name in re.findall(r'name = "(.*?)"', block):
            status, note = classify(group, name)
            label = re.sub(r'(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])', ' ', name.replace('Sample', ''))
            entries.append(dict(name=name, label=label, status=status, note=note))
        assert entries, group
        data.append(dict(group=group, title=title, key=key, examples=entries))
    names = [e['name'] for c in data for e in c['examples']]
    assert len(set(names)) == len(names) == 317
    assert Counter(names) == Counter(re.findall(r'name = "(.*?)"', examples))
    return data


def button_content(data, ftl):
    # A label or icon change in AndroidX must also change the Day demo.
    labels = {}
    cases = []
    for category in data:
        if category["group"] not in ("Buttons", "ToggleButtons"):
            continue
        source = (UPSTREAM / "samples" / (category["group"][:-1] + "Samples.kt")).read_text()
        for entry in category["examples"]:
            name = entry["name"]
            body = source.split(f"fun {name}()", 1)[1].split("\n}", 1)[0]
            label, = re.findall(r'Text\("([^"]+)"', body)
            key = labels.setdefault(label, "button_" + label.lower().replace(" ", "_"))
            icons = set(re.findall(r'Icons\.Filled\.(\w+)', body))
            icon = {frozenset(): "None", frozenset(["Edit"]): "Edit",
                    frozenset(["Favorite"]): "Heart"}[frozenset(icons)]
            cases.append(f'    "{name}" => (str::{key}, ButtonIcon::{icon}),')
    for label, key in labels.items():
        ftl.append(f"{key} = {label}")
    return ["pub enum ButtonIcon { None, Edit, Heart }",
            "pub fn sample_button(id: &str) -> (super::Text, ButtonIcon) {", "match id {", *cases,
            '_ => unreachable!("unregistered button sample {id}"),', "}", "}"]


def generate(data):
    items = [e for c in data for e in c['examples']]
    counts = Counter(e['status'] for e in items)
    print(len(data), len(items), counts)
    notes = list(dict.fromkeys(e['note'] for e in items))
    ftl = ['# Generated by catalog.py from AndroidX (Apache-2.0) and Daybrite commentary (CC-BY-SA-4.0).']
    xml = ['<!-- Generated by catalog.py from the AndroidX catalog. SPDX-License-Identifier: Apache-2.0 -->', '<resources>']
    kt = ['// Generated by catalog.py', 'package androidx.compose.material3.samples',
          'import androidx.compose.material3.catalog.library.model.*',
          'internal val catalog = listOf(']
    rs = ['// Generated by catalog.py', 'use super::{Category, Example, str};',
          '#[derive(Clone, Copy, Debug, PartialEq, Eq)]', 'pub enum Group {',
          ','.join(c['group'] for c in data), '}', 'pub static CATALOG: &[Category] = &[']
    report = ['# Material 3 coverage', '', 'Generated from [the pinned AndroidX registry](JetpackCompose/upstream/Components.kt) and [the Day example implementations](Day/src/demos.rs). See [assessment method and priorities](README.md).', '',
              ' | '.join(f'{STATUS[k]} {counts[k]}' for k in STATUS), '']
    for i, note in enumerate(notes):
        ftl.append(f'note_{i} = {note}')
    def string(key, text):
        ftl.append(f'{key} = {text}')
        xml.append(f'    <string name="{key}">{escape(text)}</string>')

    for c in data:
        key = 'category_' + c['group'].lower()
        string(key, c['title'])
        kt.append(f'    Category(R.string.{key}, {c["key"]}, listOf(')
        rs.append(f'Category {{ group: Group::{c["group"]}, title: str::{key}, examples: &[')
        report.extend([f'## {c["title"]}', '', '| AndroidX example | Day | Behavior and limits |', '|---|---|---|'])
        for e in c['examples']:
            name = e['name']
            entry = 'sample_' + name.lower()
            string(entry, e['label'])
            kt.append(f'        R.string.{entry},')
            note = notes.index(e['note'])
            rs.append(f'Example {{ id: "{name}", title: str::{entry}, status: str::{e["status"]}, note: str::note_{note}, missing: {str(e["status"] == M).lower()} }},')
            report.append(f'| `{name}` | {STATUS[e["status"]]} | {e["note"]} |')
        report.append('')
        kt.append('    )),')
        rs.append(']},')
    xml.append('</resources>')
    kt.append(')')
    rs.append('];')
    rs.extend(button_content(data, ftl))
    for key, source, marker, pattern in [
        ("versions", "ExposedDropdownMenu", "private val SampleData =", r'"([^"]+)"'),
        ("drawer", "Drawer", "val items =", r'Icons\.Default\.(\w+)'),
    ]:
        kotlin = (UPSTREAM / "samples" / (source + "Samples.kt")).read_text()
        values = re.findall(pattern, kotlin.split(marker, 1)[1].split(")", 1)[0])
        assert values, key
        rs.append(f"pub static {key.upper()}: &[super::Text] = &[")
        for i, value in enumerate(values):
            ftl.append(f"{key}_{i} = {value}")
            rs.append(f"str::{key}_{i},")
        rs.append("];")
    yield ROOT/'coverage.json', json.dumps(dict(revision=SHA, categories=data), indent=2, ensure_ascii=False)+'\n'
    yield ROOT/'COVERAGE.md', '\n'.join(report)
    yield MAIN/'res/values/catalog.xml', '\n'.join(xml)+'\n'
    yield MAIN/'java/Catalog.kt', '\n'.join(kt)+'\n'
    yield ROOT/'Day/resource/locales/en/catalog.ftl', '\n'.join(ftl)+'\n'
    yield ROOT/'Day/src/catalog.rs', subprocess.check_output(['rustfmt', '--edition', '2024'], input='\n'.join(rs), text=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    for path, output in generate(inventory()):
        if args.check:
            if path.read_text() != output:
                raise SystemExit(f'Stale {path}')
        else:
            path.write_text(output)
