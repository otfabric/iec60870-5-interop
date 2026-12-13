#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""The judge of the codec check (docs/CODEC_CHECK.md, scripts/codec.sh).

    codec_compare.py --image IMAGE --standard iec104|iec101 --runs DIR

DIR has, for every case n that ran, n.id (the case id), n.doc (the client's
result document), n.frames (the lines scripts/frame-relay.py recorded while
it ran) and, for IEC 101, n.flags (the link flags of the case: its field
sizes; the defaults of the container contract otherwise). For each case it takes the
frames the server sent that carry an ASDU, in order, and the ASDU documents
the client reported (its "asdus"), and for each ASDU the client reported:

  decode  the codec image decodes the frame; its ASDU document must equal the
          client's, field by field (numbers compared as the wire holds them);
  encode  the codec image encodes the client's ASDU document; its ASDU octets
          must equal the server's, except the day of the week and the
          summer-time bit of each CP56Time2a, which ASDU documents do not
          carry.

Three implementations meet in each ASDU: the server encoded it, the client
decoded it, the codec decodes and encodes it. Nothing here parses an ASDU:
the only octets read are the frame's length and control field (to find the
I frames of IEC 104 and the frames with user data of IEC 101) and the
positions the encode check skips.

It prints one JSON line per case: {"id", "outcome", "reason", "waivers",
"asdus", "compared", "types", "unsupportedTypes"}. outcome is "pass" (every
ASDU the codec models agreed), "fail", "known-difference" (every
difference is an entry of tests/codec/known-differences.tsv, whose waiver
ids are in "waivers"), "unsupported" (it models none of the case's ASDUs)
or "not-tested" (the case carried no ASDU the client reported).
"""

import argparse
import glob
import json
import os
import re
import struct
import subprocess
import sys

# The fields of an ASDU document that are about the ASDU, not its objects.
HEADER = ("typeId", "cot", "negative", "test", "originator", "commonAddress", "sequence", "count")


def run_codec(image, command, std, sizes, lines):
    if not lines:
        return []
    p = subprocess.run(["docker", "run", "--rm", "-i", image, command, std, *sizes],
                       input="\n".join(lines) + "\n", capture_output=True, text=True, check=False)
    out = [json.loads(line) for line in p.stdout.splitlines() if line.strip()]
    if p.returncode != 0 or len(out) != len(lines):
        sys.exit(f"codec {command}: exit {p.returncode}, {len(out)} answers for {len(lines)} inputs: {p.stderr.strip()}")
    return out


def asdu_frames(path, std):
    """The frames the server sent that carry an ASDU, in the order of the
    connections and, in each, of the wire."""
    by_conn = {}
    with open(path) as f:
        for line in f:
            parts = line.split()
            if len(parts) != 3 or parts[1] != "s2c":
                continue
            raw = bytes.fromhex(parts[2])
            if std == "iec104":
                carries = len(raw) > 6 and raw[2] & 1 == 0  # I format (IEC 60870-5-104 5.1)
            else:
                carries = raw[0] == 0x68  # variable length frame (IEC 60870-5-1 6.2.4.2)
            if carries:
                by_conn.setdefault(int(parts[0]), []).append(raw)
    return [raw for c in sorted(by_conn) for raw in by_conn[c]]


def asdu_octets(raw, std, link):
    return raw[6:] if std == "iec104" else raw[5 + link:-2]


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def same(a, b):
    if isinstance(a, bool) or isinstance(b, bool):
        return a is b
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a == b or f32(a) == f32(b)
    if isinstance(a, list) and isinstance(b, list):
        return sorted(map(str, a)) == sorted(map(str, b))
    return a == b


def differences(want, got):
    """The fields where the codec's document got differs from the client's want."""
    out = []
    for k in HEADER:
        if not same(want.get(k), got.get(k)):
            out.append(f"{k} {got.get(k)!r}, client {want.get(k)!r}")
    if want.get("type") is not None and want.get("type") != got.get("type"):
        out.append(f"type {got.get('type')!r}, client {want.get('type')!r}")
    wo, go = want.get("objects") or [], got.get("objects") or []
    if len(wo) != len(go):
        out.append(f"{len(go)} objects, client {len(wo)}")
        return out
    for i, (w, g) in enumerate(zip(wo, go)):
        for k in sorted(set(w) | set(g)):
            if not same(w.get(k), g.get(k)):
                out.append(f"object {i} {k} {g.get(k)!r}, client {w.get(k)!r}")
    return out


def masked(octets, std, sizes, element, doc):
    """octets with the day-of-week and summer-time bits of every CP56Time2a
    cleared: the last seven octets of every element of a type whose objects
    have a time."""
    objects = doc.get("objects") or []
    if not objects or "time" not in objects[0] or not element:
        return octets
    cot, ca, ioa = (2, 2, 3) if std == "iec104" else (sizes["cot"], sizes["ca"], sizes["ioa"])
    b = bytearray(octets)
    pos = 2 + cot + ca
    for i in range(len(objects)):
        if i == 0 or not doc.get("sequence"):
            pos += ioa
        t = pos + element - 7
        if t + 5 <= len(b):
            b[t + 3] &= 0x7F  # SU
            b[t + 4] &= 0x1F  # day of week
        pos += element
    return bytes(b)


def case_sizes(path):
    """The field sizes of a case from its link flags (IEC 101; the defaults
    of the container contract's link flags otherwise)."""
    sizes = {"link": 1, "cot": 1, "ca": 1, "ioa": 2}
    names = {"--link-address-size": "link", "--cot-size": "cot", "--ca-size": "ca", "--ioa-size": "ioa"}
    if os.path.exists(path):
        with open(path) as f:
            args = f.read().split()
        for flag, value in zip(args, args[1:]):
            if flag in names:
                sizes[names[flag]] = int(value)
    return sizes


def known_differences(path, codec, version, std):
    """The entries of the known-differences file for this codec, version
    and standard: (compiled regex, waiver id)."""
    out = []
    if not path or not os.path.exists(path):
        return out
    with open(path) as f:
        for line in f:
            if not line.strip() or line.startswith("#"):
                continue
            cols = line.rstrip("\n").split("\t")
            if len(cols) < 7:
                sys.exit(f"{path}: {len(cols)} columns, not 7: {line.strip()}")
            if cols[0] == codec and cols[1] == version and cols[2] in ("*", std):
                out.append((re.compile(cols[3]), cols[5]))
    return out


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--image", required=True)
    p.add_argument("--standard", choices=["iec104", "iec101"], required=True)
    p.add_argument("--runs", required=True)
    p.add_argument("--codec", default="")
    p.add_argument("--codec-version", default="")
    p.add_argument("--known", default="")
    a = p.parse_args()
    std = a.standard
    known = known_differences(a.known, a.codec, a.codec_version, std)

    # Pair the client's documents with the server's frames, case by case.
    cases = []
    for path in sorted(glob.glob(os.path.join(a.runs, "*.id")), key=lambda x: int(os.path.basename(x)[:-3])):
        n = path[:-3]
        with open(path) as f:
            case_id = f.read().strip()
        try:
            with open(n + ".doc") as f:
                docs = json.loads(f.read() or "{}").get("asdus") or []
        except json.JSONDecodeError:
            docs = []
        sizes = case_sizes(n + ".flags")
        frames = asdu_frames(n + ".frames", std)
        pairs, j, unmatched = [], 0, 0
        type_at = 6 if std == "iec104" else 5 + sizes["link"]
        for d in docs:
            # A client's library may drop an ASDU it does not model; skip the
            # frames up to the next one of the same type identification.
            while j < len(frames) and frames[j][type_at] != d.get("typeId"):
                j += 1
            if j == len(frames):
                unmatched += 1
                continue
            pairs.append((d, frames[j]))
            j += 1
        cases.append((case_id, sizes, pairs, unmatched, len(docs)))

    # One decode and one encode call per set of field sizes.
    answers = {}
    for key in {tuple(sorted(c[1].items())) for c in cases}:
        sz = dict(key)
        flags = [] if std == "iec104" else [
            "--link-address-size", str(sz["link"]), "--cot-size", str(sz["cot"]),
            "--ca-size", str(sz["ca"]), "--ioa-size", str(sz["ioa"])]
        group = [pr for c in cases if c[1] == sz for pr in c[2]]
        answers[key] = (iter(run_codec(a.image, "decode", std, flags, [raw.hex() for _, raw in group])),
                        iter(run_codec(a.image, "encode", std, flags, [json.dumps(d) for d, _ in group])))

    for case_id, sizes, pairs, unmatched, n_docs in cases:
        decoded, encoded = answers[tuple(sorted(sizes.items()))]
        fails, unsupported, compared, types, missing = [], 0, 0, set(), set()
        for d, raw in pairs:
            dec, enc = next(decoded), next(encoded)
            name = d.get("type") or f"type {d.get('typeId')}"
            if d.get("type") is None:
                continue  # the client does not model it: nothing to compare with
            if not dec["ok"] and dec["error"]["code"] == "unsupported":
                unsupported += 1
                missing.add(name)
                continue
            compared += 1
            types.add(name)
            if not dec["ok"]:
                fails.append(f"decode {name}: {dec['error']['message']}")
            else:
                for diff in differences(d, dec["asdu"]):
                    fails.append(f"decode {name}: {diff}")
            if not enc["ok"]:
                fails.append(f"encode {name}: {enc['error']['message']}")
            else:
                want = masked(asdu_octets(raw, std, sizes["link"]), std, sizes, enc["elementSize"], d)
                got = masked(asdu_octets(bytes.fromhex(enc["frame"]), std, sizes["link"]),
                             std, sizes, enc["elementSize"], d)
                if want != got:
                    fails.append(f"encode {name}: {got.hex()}, server sent {want.hex()}")
        if unmatched:
            fails.append(f"{unmatched} of the client's ASDUs not found among the server's frames")
        fails = list(dict.fromkeys(fails))
        waivers = []
        for msg in fails:
            ids = [w for rx, w in known if rx.search(msg)]
            waivers.append(ids[0] if ids else None)
        if fails and all(waivers):
            outcome = "known-difference"
        elif fails:
            outcome = "fail"
        elif compared:
            outcome = "pass"
        elif unsupported:
            outcome = "unsupported"
            fails.append("the codec does not model " + ", ".join(sorted(missing)))
        else:
            outcome = "not-tested"
        print(json.dumps({"id": case_id, "outcome": outcome, "reason": "; ".join(fails),
                          "waivers": sorted({w for w in waivers if w}) if outcome == "known-difference" else [],
                          "asdus": n_docs, "compared": compared, "types": sorted(types),
                          "unsupportedTypes": sorted(missing)}))


if __name__ == "__main__":
    main()
