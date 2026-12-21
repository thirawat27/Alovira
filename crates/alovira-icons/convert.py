"""Turns the files in `svg` into `src/list.rs`.

convert.py          writes the list
convert.py --check  fails if the list is not what the files say

A file has a `<title>`, `<path>` elements on a grid of 24 by 24 and, to cut a hole, a
`<g mask="url(#…)">` around what is cut. The black paths of the mask are the hole.
"""

import re
import sys
import xml.etree.ElementTree as ElementTree
from pathlib import Path

HERE = Path(__file__).parent
SVG = "{http://www.w3.org/2000/svg}"
LINE = "1.9"


def layer(path, cut):
    d = path.get("d")
    if not d or re.search(r'[^-MmLlHhVvCcSsQqTtAaZz0-9., ]', d):
        raise ValueError(f"cannot read the path {d}")
    if path.get("stroke") == "none":
        code = f'Layer::solid("{d}")'
    else:
        code = f'Layer::line("{d}")'
        width = path.get("stroke-width", LINE)
        if width != LINE:
            code += f".width({float(width)})"
    return code + (".cut()" if cut else "")


def layers(parent, masks):
    found = []
    for child in parent:
        if child.tag == SVG + "path":
            found.append(layer(child, False))
        elif child.tag == SVG + "g" and set(child.attrib) == {"mask"}:
            found += layers(child, masks)
            hole = masks[child.get("mask").removeprefix("url(#").removesuffix(")")]
            found += [layer(p, True) for p in hole if p.get("fill") != "#fff"]
        elif child.tag not in (SVG + "title", SVG + "mask"):
            raise ValueError(f"cannot read <{child.tag.removeprefix(SVG)}>")
    return found


def constant(file):
    root = ElementTree.parse(file).getroot()
    if root.get("viewBox") != "0 0 24 24":
        raise ValueError("the grid is not 24 by 24")
    label = root.findtext(SVG + "title")
    if not re.fullmatch(r"[A-Za-z0-9 ,-]+", label or ""):
        raise ValueError("it needs a title in plain words")
    parts = layers(root, {m.get("id"): m for m in root.iter(SVG + "mask")})
    if not parts:
        raise ValueError("it is empty")
    name = file.stem.replace("-", "_").upper()
    if not re.fullmatch(r"[A-Z][A-Z0-9_]*", name):
        raise ValueError("its name is not one for a constant")
    call = re.fullmatch(r'Layer::(line|solid)(\("[^"]*")\)', parts[0])
    if len(parts) == 1 and call:
        icon = f'Icon::{call[1]}("{label}", {call[2][1:]})'
    else:
        icon = f'Icon::layers("{label}", &[{", ".join(parts)}])'
    return name, f"/// {label}.\npub const {name}: Icon = {icon};\n"


def generate():
    found = []
    for file in sorted((HERE / "svg").glob("*.svg"), key=lambda f: f.stem):
        try:
            found.append(constant(file))
        except (ValueError, ElementTree.ParseError) as e:
            sys.exit(f"{file.name}: {e}")
    names = "".join(f'    ("{name}", {name}),\n' for name, _ in found)
    return (
        "// Written by `convert.py` from the files in `svg`. Change those instead.\n\n"
        "use alovira_core::{Icon, Layer};\n\n"
        + "".join(code for _, code in found)
        + "\n/// All icons with their names, sorted by name. A program that uses this holds them all.\n"
        f"pub const ALL: &[(&str, Icon)] = &[\n{names}];\n"
    )


target = HERE / "src" / "list.rs"
code = generate()
if sys.argv[1:] == ["--check"]:
    if not target.exists() or target.read_text(encoding="utf-8") != code:
        sys.exit("src/list.rs is old. Run convert.py")
elif sys.argv[1:]:
    sys.exit(__doc__)
else:
    target.write_text(code, encoding="utf-8", newline="\n")
