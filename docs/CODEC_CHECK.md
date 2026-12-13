# Codec check

Some independent implementations of IEC 60870-5 are codecs only: they
encode and decode ASDUs and frames but have no station, no link procedures
and no session, so the container contract (docs/CONTAINER_CONTRACT.md),
which runs stations against each other, cannot hold them. The codec check
gives them a narrower job: agree, ASDU by ASDU, with the frames the
reference stations exchange.

It is evidence about one codec's reading and writing of ASDUs, nothing
more. It is not part of the container contract, has no adapter image, and
says nothing about link layers, sessions or timers. A codec is never an
oracle for a station: where it and the stations disagree, the stations'
agreement among themselves (scripts/interop.sh) decides which reading is the
standard's, and the clause is cited in tests/codec/known-differences.tsv.

## How it works

`scripts/codec.sh <standard> <client> <server>...` runs every case of
`tests/<standard>/cases.tsv` with the client against each server, through
`scripts/frame-relay.py`, a TCP relay that records the frames it passes on
without touching them. The expected outcome of each case is not checked
here (scripts/interop.sh does that); the cases are only traffic. Then
`scripts/codec_compare.py`, for every ASDU the server sent and the client
reported in its result document (`asdus`), pairs the frame with the client's
ASDU document and has the codec image:

- **decode** the frame. Its ASDU document must equal the client's, field by
  field: header (type, cause, P/N, test, originator, common address, SQ,
  number of objects) and every object. Floating-point values are compared
  as the 32-bit floats the wire holds.
- **encode** the client's ASDU document. Its ASDU octets must equal the
  server's, except the day of the week and the summer-time bit of every
  CP56Time2a, which ASDU documents do not carry.

So three implementations meet in every ASDU: the server encoded it, the
client decoded it, the codec decodes and encodes it.

Each case is one result in results.json (interop-result-v1), with the id
`<standard>[.<link mode>].codec.<case>`, the codec in the client role and
the station that sent the frames in the server role:

| outcome | when |
|---|---|
| pass | every ASDU of the case the codec models agreed both ways |
| fail | a difference not in tests/codec/known-differences.tsv |
| known-difference | every difference is a listed entry (its waiver id is on the result); never a pass |
| unsupported | the codec models none of the case's ASDUs (file transfer, for example) |
| not-tested | the case carried no ASDU the client reported |

An entry of tests/codec/known-differences.tsv that no case shows fails the
run as stale, like tests/<standard>/known-bugs.tsv.

The IEC 101 cases set their own field sizes; the relay, the server and the
codec get the sizes of each case, and a case whose sizes the client or the
server does not declare is left out, as in scripts/interop.sh.

## Codecs

| Codec | Language | Licence | Pin | Image |
|---|---|---|---|---|
| [roboplc/iec60870-5](https://github.com/roboplc/iec60870-5) | Rust | Bohemia Automation License: free for testing and education | `ba53218f` (crate 0.2.1, 2026-03-01) | `codec/roboplc`, built in CI, **never published** |

`codec/roboplc` is a small MIT tool around the unmodified library:
`codec decode|encode iec104|iec101 [--link-address-size N --cot-size N
--ca-size N --ioa-size N]` reads one hex frame or ASDU document per line and
writes one JSON answer per line; `codec print-capabilities` names the pin.
A type the library does not model is `unsupported`; a library panic is
caught and reported as `malformed`. roboplc models no file transfer
(types 120 to 127) and no security extension.

The image is not published or released: the licence allows testing but not
redistribution as part of another product, so it exists only in the CI
runner that builds it.

## Running it

```sh
make image-codec-roboplc images
make codec            # IEC 104 against every server, IEC 101 in both link modes
make codec-iec104     # one standard
```

`REPORT_DIR=reports/codec make codec` keeps results.json and, per server,
every case's frames (`<n>.frames`), client document (`<n>.doc`) and flags.

## What it found

See tests/codec/known-differences.tsv and docs/COMPATIBILITY.md.
