"""Author two detached SCRIBE drafts and host-readable placement previews."""

import argparse
import json
from copy import deepcopy
from pathlib import Path

from blackaxiom.authoring import Project, Reference

HERE = Path(__file__).resolve().parent


def read(case, inputs=HERE):
    return json.loads((inputs / (case + ".json")).read_text(encoding="utf8"))


def workshop(scene, existing, reasons):
    _, x, y, z, width, depth, height = existing[scene["support"]]["parts"][0]
    w, d, h = scene["size"]
    top = z + height / 2
    for offset in scene["poses"]:
        if abs(offset) * 2 + w > width or d > depth:
            reasons.append([offset, "overhang"])
            continue
        if any(
            offset + w / 2 > lo and offset - w / 2 < hi for lo, hi in scene["clear"]
        ):
            reasons.append([offset, "protected strip"])
            continue
        cx = x + offset
        if any(
            abs(cx - px) * 2 < w + pw
            and abs(y - py) * 2 < d + pd
            and pz + ph / 2 > top
            and pz - ph / 2 < top + h
            for obj in existing.values()
            for _, px, py, pz, pw, pd, ph in obj["parts"]
        ):
            reasons.append([offset, "occupied"])
            continue
        return offset, [
            ["oak", cx, y, top + (h - 8) / 2, w, d, h - 8],
            ["dark", cx, y, top + h - 4, w, d, 8],
        ]
    return None, []


def quay(scene, existing, reasons):
    depth = scene["depth"]
    winner = None, []
    for key, heights in scene["pads"].items():
        if len(heights) != 4 or any(h is None for h in heights):
            if not winner[1]:
                reasons.append([key, "missing contact"])
            continue
        _, x, y, z, width, span, height = existing[key]["parts"][0]
        top = z + height / 2
        cy = y - span / 2 + depth / 2
        feet = [
            (x + dx, cy + dy)
            for dx in (-700, 700)
            for dy in (40 - depth / 2, depth / 2 - 40)
        ]
        if min(heights) < 0 or width < 1480 or depth < 160:
            reasons.append([key, "invalid support"])
            continue
        # Pad heights are measured above the base. Show the contacts in the authored scene.
        for (px, py), lift in zip(feet, heights):
            if lift:
                existing[key]["parts"].append(
                    ["stone", px, py, top + lift / 2, 80, 80, lift]
                )
        if winner[1]:
            continue
        if span - depth < scene["route"]:
            reasons.append([key, "route", span - depth])
        elif max(heights) - min(heights) > scene["adjustment"]:
            reasons.append([key, "height spread", max(heights) - min(heights)])
        else:
            beam = top + 1500 + max(heights)
            parts = []
            for (px, py), lift in zip(feet, heights):
                bottom = top + lift
                parts.append(
                    ["dark", px, py, (bottom + beam) / 2, 80, 80, beam - bottom]
                )
            for py in (feet[0][1], feet[1][1]):
                parts.append(["oak", x, py, beam + 40, 1480, 80, 80])
            parts.append(["cloth", x, feet[0][1], beam - 450, 1280, 24, 900])
            winner = key, parts
    return winner


def plan(scene):
    existing = {o["id"]: deepcopy(o) for o in scene["existing"]}
    if len(existing) != len(scene["existing"]) or scene["add"]["id"] in existing:
        raise ValueError("Duplicate placement ID")
    rejected = []
    choose = {"workshop": workshop, "quay": quay}[scene["id"]]
    selected, parts = choose(scene, existing, rejected)
    return dict(
        region=scene["id"],
        existing=list(existing.values()),
        selected=selected,
        rejected=rejected,
        additions=[dict(scene["add"], parts=parts)] if parts else [],
    )


def export(base, scene, result, folder, scribe):
    draft = base.edit()
    region = result["region"]
    rows = [(Reference(region, "region", region), scene["mark"])]
    for obj in result["existing"] + result["additions"]:
        rows.append((Reference(region, "placement", obj["id"]), obj["mark"]))
    for ref, mark in rows:
        if any(
            all(old.get(k) == v for k, v in vars(ref).items())
            for old in base.source.get("references", [])
        ):
            raise ValueError(
                f"Existing project reference {ref}. Reconcile before adding."
            )
        draft.asset.represents(ref, mark, scope="coast:scene")
    dist = draft.export(folder, scribe=scribe)
    (catalog,) = dist.glob("*.sigil.json")
    links = json.loads(catalog.read_text(encoding="utf8"))["associations"]
    for ref, mark in rows:
        matches = [
            e
            for e in links
            if e["reference"] == vars(ref)
            and e["symbol"] == dict(kind="mark", id=mark)
            and e["scope"] == "coast:scene"
        ]
        if len(matches) != 1:
            raise ValueError(f"Unexpected exported association for {ref}")
    (folder / "preview.json").write_text(json.dumps(result, indent=2), encoding="utf8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--scribe", type=Path)
    parser.add_argument(
        "--project", type=Path, default=HERE.parent / "market/project.json"
    )
    parser.add_argument(
        "--inputs", type=Path, default=HERE, help="Directory of host snapshots"
    )
    parser.add_argument("--case", choices=["interior", "exterior"])
    args = parser.parse_args()
    base = Project.read(args.project)
    before = base.fingerprint()
    args.output.mkdir(parents=True, exist_ok=False)
    for case in [args.case] if args.case else ["interior", "exterior"]:
        scene = read(case, args.inputs)
        result = plan(scene)
        export(
            base,
            scene,
            result,
            args.output / case,
            args.scribe.resolve() if args.scribe else None,
        )
        print(case, result["selected"], result["rejected"])
    if base.fingerprint() != before:
        raise RuntimeError("Source changed")


if __name__ == "__main__":
    main()
