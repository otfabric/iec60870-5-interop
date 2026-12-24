# Compatibility

What the self-tests of this repository showed, with exact counts. A count is
the number of outcomes in `reports/results.json` (interop-result-v1); only
`pass` passes. The sections below are the local runs made while each part was
built (Docker for macOS, linux/arm64 engine, `:dev` images); the Release
workflow repeats the smoke and cross-stack runs natively on amd64 and arm64
before it publishes the images of a version.

Reproduce: `make images`, then `make documents` (or the commands per row).

Repeated for v0.9.1 on 2026-12-24 (linux/arm64, `:dev` images) after
digitalpetri `a94e5c8`, go-iecp5 v0.7.1 and new base image digests, on the
cases of v0.9.0: every smoke run passes; IEC 101 1521 pass and 99 unsupported
unbalanced, 1712 pass and no known difference balanced; IEC 103 39 pass, 69
known-difference, 41 unsupported; 0 fail. Of the IEC 104 images only the base
digests changed. `reports/` still holds the v0.7.1 run.

Repeated for v0.7.1 on 2026-12-13 (`make ci`, linux/arm64, `:dev` images)
after Go 1.27.5 and go-iecp5 v0.5.1 (issue #27): the same counts as v0.7.0
below, 0 fail; `reports/` holds that run (5857 pass, 667 unsupported, 153
known-difference, 0 schema errors).

Repeated for v0.7.0 on 2026-12-09 (`make ci`, linux/arm64, `:dev` images)
after the upstream bumps of issue #11 (digitalpetri `97e2c38`, ARIEC103
v1.2.31-5-g41c4280, go-iecp5 v0.5.0, new base image digests): every smoke
run and every cross-stack count is the same as in the sections below (IEC 101
1064 pass and 45 unsupported unbalanced, 913 pass and 64 known-difference
balanced; IEC 103 36 pass, 45 known-difference, 39 unsupported; IEC 104 3071
pass, 44 known-difference, 583 unsupported; 0 fail), and `reports/` holds
that run: 5857 pass, 0 fail, 667 unsupported, 153 known-difference; 13
capability documents and 2590 client result documents, 0 schema errors. The
versions named in the frame tables below are those of the runs that recorded
the frames; the ARIEC103 entries of tests/iec103/known-bugs.tsv moved to
v1.2.31-5-g41c4280 (documentation commits only) and still reproduce.

`reports/results.json` is the full `make documents` run of contract 2.3
(commit 834a191, 2026-11-11, linux/arm64, `:dev` images): 5857 pass, 0 fail,
667 unsupported, 153 known-difference, 0 infra-error. The 13 capability
documents and 2590 client result documents kept in `reports/` validate against
`schemas/` (`scripts/validate-documents.py`, 0 errors). The digitalpetri
station was changed after that run (it now waits for each reply of a command
to leave before it queues the next, RELEASE.md v0.4.0); its smoke runs and the
IEC 101 cross-stack runs were repeated on the changed image: 48 + 48 smoke,
1064 pass and 45 unsupported unbalanced, 913 pass and 64 known-difference
balanced, 0 fail.

## Codec check

docs/CODEC_CHECK.md. `make codec` on 2026-12-13 (linux/arm64, `:dev`
images), codec roboplc/iec60870-5 `ba53218f`, client lib60870, every station
of the standard a server:

| Run | pass | known-difference | unsupported | not-tested | fail |
|---|---|---|---|---|---|
| IEC 104, servers lib60870, openmuc, wendy512, cbsigma, part5 | 108 | 49 | 20 | 18 | 0 |
| IEC 101 unbalanced, servers lib60870, cbsigma, digitalpetri | 165 | 3 | 0 | 15 | 0 |
| IEC 101 balanced, same servers | 171 | 3 | 0 | 18 | 0 |

Unsupported: the file transfer cases (types 120 to 127, not in roboplc).
Not-tested: cases that carry no ASDU the client reports (connect, monitor).
Every ASDU type of the cases outside file transfer was compared both ways,
29 types in IEC 104 (single, double and step points, bitstrings, the three
measured values, totals, with and without CP56Time2a; every command type,
interrogations, read, clock synchronisation, test command and reset).

Known differences of roboplc `ba53218` (tests/codec/known-differences.tsv):

| Waiver | What | Shows in |
|---|---|---|
| `roboplc-iec104-cot-pn-test-swapped` | Telegram104 decodes P/N from bit 8 and T from bit 7 of the cause of transmission ([telegram104.rs#L539-L540](https://github.com/roboplc/iec60870-5/blob/ba53218f21b5bcd52e25c82748878490469698e0/src/telegram104.rs#L539-L540)); IEC 60870-5-101:2003 7.2.3 has T in bit 8, P/N in bit 7. Every negative confirmation decodes as positive with the test bit set. | IEC 104, every server |
| `roboplc-c-ts-ta-1-tsc-byte-order` | TSC of C_TS_TA_1 read and written big-endian ([datatype.rs#L2579-L2588](https://github.com/roboplc/iec60870-5/blob/ba53218f21b5bcd52e25c82748878490469698e0/src/types/datatype.rs#L2579-L2588)); every station and the client put the low octet first, as for every other fixed-size value | IEC 104, every server |
| `roboplc-dco-dcs-one-bit` | DCO decoded with `value & 0b1` for the two-bit DCS ([datatype.rs#L1641](https://github.com/roboplc/iec60870-5/blob/ba53218f21b5bcd52e25c82748878490469698e0/src/types/datatype.rs#L1641)); C_DC_NA_1 with DCS 3 decodes as 1 | IEC 101 and 104, every server |

Filed upstream by the maintainer, each with a fix:
[roboplc/iec60870-5#2](https://github.com/roboplc/iec60870-5/issues/2)
(cause of transmission, fix [#5](https://github.com/roboplc/iec60870-5/pull/5)),
[#3](https://github.com/roboplc/iec60870-5/issues/3) (TSC, fix
[#6](https://github.com/roboplc/iec60870-5/pull/6)) and
[#4](https://github.com/roboplc/iec60870-5/issues/4) (DCO, fix
[#7](https://github.com/roboplc/iec60870-5/pull/7)). Tracked in
[#30](https://github.com/otfabric/iec60870-5-interop/issues/30).

## IEC 60870-5-101

### Contract 2.3: three stacks, field sizes (2026-11-11)

Run on the `:dev` images of all three IEC 101 adapters built from the
branch of contract 2.3 (interop_version 0.4.0, before its release), on
linux/arm64. Documents were not kept (`make documents` was not run for this
change), so the counts are those `scripts/interop.sh` and `scripts/smoke.sh`
printed. The three IEC 101 capability documents (kept by a smoke run with
`REPORT_DIR`) and eleven client result documents of digitalpetri (every
operation, and a link that does not start) validate against `schemas/`
(`scripts/validate-documents.py`, 0 errors).

| Run | Command | pass | fail | other |
|-----|---------|-----:|-----:|------:|
| smoke lib60870, cbsigma, digitalpetri, each link mode | `make smoke-iec101` | 6 x 48 | 0 | 0 |
| cross-stack, unbalanced | `LINK_MODE=unbalanced scripts/interop.sh iec101 lib60870 cbsigma digitalpetri` | 1064 | 0 | 45 unsupported |
| cross-stack, balanced | `LINK_MODE=balanced scripts/interop.sh iec101 lib60870 cbsigma digitalpetri` | 913 | 0 | 64 known-difference |

Nine pairings on the 64 cases of `tests/iec101/cases.tsv` (31 with the
default field sizes, 33 `case.fields-*`), plus the value and session checks.

- **Unsupported (unbalanced, 45):** digitalpetri's client on the cases whose
  request carries a common address other than the link address (255, 7,
  65535, 255 with two octets, link address 300 with common address 1:
  6 cases x 3 servers; `unbalancedCommonAddress` false), and the three
  `case.fields-0112.*` cases (no link address field, balanced only) for all
  nine pairings.
- **Known difference (balanced, 64), fixed upstream after `97e2c38`** (the
  runs since v0.9.1 pin `a94e5c8` and have none): every case, value and session check of
  cbsigma's client against digitalpetri's server that sends an ASDU
  (`digitalpetri-balanced-server-no-link-reset` in
  `tests/iec101/known-bugs.tsv` up to v0.9.0). A balanced digitalpetri station never
  initializes its own primary direction: frames of the run (IEC101_TRACE=1,
  cbsigma client, digitalpetri server, one-octet link address 1):

  ```text
  <- 10 c9 01 ca 16                       request status of link (9)
  -> 10 0b 01 0c 16                       status of link (11)
  <- 10 c0 01 c1 16                       reset of remote link (0)
  -> e5                                   ACK
  <- 68 09 09 68 f3 01 64 01 06 01 00 00 14 74 16   C_IC_NA_1 act, FCB 1
  -> e5                                   ACK
  -> 68 09 09 68 73 01 64 01 07 01 00 00 14 f5 16   C_IC_NA_1 actcon, FCV 1, FCB 1, no status/reset before it
     (repeated three times, no answer; the line is closed)
  ```

  IEC 60870-5-101:2003 clause 6 (balanced transmission, figures 8 and 9)
  has each station reset the other's link before user data: the primary
  sends request status of link and reset of remote link, and a secondary
  that was not reset answers only those two. cB-Sigma's secondary keeps
  that state and ignores the data, and so does the client of go-iec60870-5
  (a consumer, in its suite against the same image); lib60870-C and digitalpetri accept user
  data on a secondary that was never reset, so their pairings with a
  digitalpetri station pass. The library code is
  `BalancedEngine` (only the CLIENT role runs the bring-up).
- digitalpetri's client and server agree with lib60870-C and cB-Sigma on
  every other case in both modes, including all field-size cases: two-octet
  link address (also 300), cause with originator address, common address
  (broadcast 65535; 255 an ordinary address), three-octet object address
  (70000 refused with cause 47), and the balanced line without a link address
  field.

### Contract 2.2: two stacks (2026-11-11)

| Run | Command | pass | fail | other |
|-----|---------|-----:|-----:|------:|
| smoke lib60870, unbalanced | `LINK_MODE=unbalanced scripts/smoke.sh iec101 lib60870` | 46 | 0 | 0 |
| smoke lib60870, balanced | `LINK_MODE=balanced scripts/smoke.sh iec101 lib60870` | 46 | 0 | 0 |
| smoke cbsigma, unbalanced | `LINK_MODE=unbalanced scripts/smoke.sh iec101 cbsigma` | 46 | 0 | 0 |
| smoke cbsigma, balanced | `LINK_MODE=balanced scripts/smoke.sh iec101 cbsigma` | 46 | 0 | 0 |
| cross-stack, unbalanced | `LINK_MODE=unbalanced scripts/interop.sh iec101 lib60870 cbsigma` | 245 | 0 | 0 |
| cross-stack, balanced | `LINK_MODE=balanced scripts/interop.sh iec101 lib60870 cbsigma` | 245 | 0 | 0 |

A cross-stack run is every client against every server (lib60870 →
lib60870, cbsigma → lib60870, lib60870 → cbsigma, cbsigma → cbsigma) on the
31 cases of `tests/iec101/cases.tsv`: 124 outcome checks plus 93 checks that
all four pairings return the same normalized result document, then 20 value
checks (interrogation and counter interrogation return the fixture, a set
point is reported and read back, a single command shows in the next
interrogation) and 8 session checks (a line idle for 3 s stays up; the next
connection is served). Both cross-stack runs were repeated once more without
keeping documents, with the same result (245/0 each).

So in both link modes lib60870-C v2.4.1 and cB-Sigma/iec60870 v0.3.0 agree,
in both roles, on: link start-up, general and counter interrogation
(including the broadcast common address 255 and the refusal of an unknown
one with cause 46), read (and cause 47 for an unknown address), clock
synchronization, the test command C_TS_NA_1, direct, select, select-before-
operate and cancelled commands of all six command types, the refusals of the
fixture (select required, invalid double and step states, unknown object),
and the spontaneous M_*_TB_1 report after a command.

The smoke tests also exercise, per adapter against itself: two-octet link
address, cause of transmission (with originator address 9 echoed) and common
address with a three-octet object address; a link that does not start
(`link-init-timeout`, exit 3); a second connection while one is served
(refused).

### Not shown by the contract 2.2 run

- The pair is not two fully independent oracles: cB-Sigma's IEC 101 link was
  debugged against lib60870-C (docs/REFERENCE_STACKS.md). digitalpetri is
  the third peer since contract 2.3 (above).
- Non-default field sizes were not run across stacks, only each adapter
  against itself (they are since contract 2.3, above).
- Balanced mode with distinct link addresses (`--remote-link-address` other
  than `--link-address`): cbsigma cannot, and no lib60870 pairing ran it.
- `--link-address-size 0` was not run (it is since contract 2.3).
- Interrogation groups and qualities on M_BO_NA_1 have no IEC 101 fixture yet.

Not shown by the contract 2.3 run either:

- A one-octet information object address: no field-size case uses
  `--ioa-size 1` (the four other sets are 0112, 1213, 2122 and 2223).
- Balanced mode with distinct link addresses across stacks: no case of
  `tests/iec101/cases.tsv` passes `--remote-link-address`.
- digitalpetri's unbalanced client when the common address differs from the
  link address: it declares `unbalancedCommonAddress` false, so those cases
  are unsupported (above).

### Observations

- A balanced lib60870 station (and station A) accepts frames whatever link
  address they carry; cB-Sigma ignores frames for another address. Both
  readings are possible on a point-to-point balanced line, so this is not
  listed as a defect.
- lib60870's CS101 slave keeps its link state machine and queues across what
  is, for it, one serial port. With one slave for the life of the process, a
  balanced lib60870 station lost the first ASDU (the confirmation) of most
  operations after the first connection, against a lib60870 controlling
  station; the likely cause is link state (frame count bit, primary link
  state) carried over from the previous connection. The adapter now creates a new slave for
  every connection (contract: every connection is a line that has just come
  up). This was a harness issue, not a defect of lib60870.
- Before that change and a client rebuild, one manual run of lib60870 (client)
  against cbsigma (server), balanced, lost the first ASDU of most operations.
  It did not reproduce afterwards: three manual repeats and three full
  cross-stack runs passed. The cause is not established.

### Known upstream defects

None open. `digitalpetri-balanced-server-no-link-reset`, from the contract
2.3 run (a balanced digitalpetri station sent user data without resetting the
controlling station's link first; evidence above), is fixed in the pinned
`a94e5c8`.

## IEC 60870-5-102

**There is no open IEC 102 controlled station, so nothing here is a
cross-stack result.** The one image, `iec102-gisce` (gisce/iec870ree v0.14.1,
the controlling station of the Spanish REE profile), is smoke-tested against
`tests/iec102/meter.py`, a scripted meter written in this repository from
CONTAINER_CONTRACT.md and FIXTURES.md ("IEC 102"). The scripted meter is
**not an independent implementation of IEC 60870-5-102**: it answers the
frames the contract's operations send, as the contract describes them. A pass
shows that the image keeps the contract (flags, exit codes, documents) and
that gisce's requests and decoding agree with the contract's frames and the
fixture's values; it says nothing about how gisce meets real meters, and the
contract's frames are themselves an interpretation (we hold neither IEC
60870-5-102 nor an REE document). versions.yaml keeps the image
`experimental`.

Run locally on 2026-11-11 (linux/arm64, the `:dev` image of this commit),
with `REPORT_DIR` set: 61 pass, 0 fail, 0 other; the capability document and
the 18 client result documents kept validate against `schemas/` (0 errors).

| Run | Command | pass | fail | other |
|-----|---------|-----:|-----:|------:|
| smoke gisce (client, against the scripted meter) | `scripts/smoke.sh iec102 gisce` | 61 | 0 | 0 |

The 61: the capability document with its IEC 102 fields and the baked
fixture (11); 30 usage errors that never touch the network (every flag that
does not exist for IEC 102, field sizes the image lacks, REE operations
without `--profile ree`, malformed times, `server` of a client-only image);
a connection that cannot be made (exit 3); and 19 checks of operations
against the scripted meter, each compared with the fixture (one of them that
the result is one line): link start-up failure on another link address
(`link-init-timeout`), `connect` with and without the REE session, a wrong
access key (`login-refused`), `read-product`, `read-time` (the fixture's
clock), `read-totals` absolute, incremental in a session, and two periods of
addresses 1..3 (every period, address, value, quality octet and period end
equal to the fixture), four refusals (causes 18, 16, 17 and 16 for another
common address), `read-tariff` current, stored in a range and of a register
the station lacks (cause 16), `set-time` and the time read back.

What gisce sent, as its own log shows it (read-totals of one period in a
session):

```text
10 49 01 00 4A 16                         request status of link
10 40 01 00 41 16                         reset of remote link
68 0D 0D 68 73 01 00 B7 01 06 01 00 00 07 00 00 00 3A 16
                                          C_AC_NA_2, VSQ 1, cause 6, CA 1, record 0, key 7
10 5B 01 00 5C 16                         request class 2 (FCB alternating from here)
68 15 15 68 73 01 00 7A 01 06 01 00 0B 01 02 00 02 81 01 1A 00 02 81 01 1A 40 16
                                          C_CI_NT_2, record 11, addresses 1..2, 2026-01-01 02:00 (Thursday) twice
68 09 09 68 73 01 00 BB 00 06 01 00 00 36 16
                                          C_FS_NA_2, VSQ 0
```

### Not shown by these runs

- Any independent controlled station: none exists (REFERENCE_STACKS.md).
- One-octet link or common addresses: gisce has two octets only.
- The single character E5h: gisce cannot parse it (its frame parser raises
  on that start octet), so it needs a station that answers with fixed
  frames, as the contract's station does. Read in the source, not run.
- The read commands other than C_CI_NT_2 and C_CI_NU_2, single points
  (C_SP_NB_2), blocks (C_CB_UN_2), configuration, contracted powers and
  special days: no operation in contract 2.2.
- The image was built for linux/amd64 under emulation and printed its
  version there (2026-11-11); the smoke test ran on linux/arm64 only.

### Known upstream defects

None recorded (`tests/iec102/known-bugs.tsv` is empty). Seen in gisce's
source and handled by the adapter, not by the contract: `authenticate`
returns the first frame it receives and ignores the P/N bit (the adapter
reads the confirmation from the frames); its own TCP transport waits 5 s
after connecting and never notices a closed connection (the adapter brings
its own); `M_TA_VX_2` decodes the first tariff record of an ASDU only (the
contract's station sends one per ASDU); `read_absolute_values` and its
siblings fix the address range to 1..8 and the record to its register names
(the adapter sets them on the request object).

## IEC 60870-5-103

### Contract 2.1 run

Run locally on 2026-11-11 (linux/arm64, `:dev` images of this commit), with
`REPORT_DIR` set; `results.json` of the IEC 103 runs: 182 pass, 0 fail,
4 unsupported, 45 known-difference, 0 infra-error. The 4 capability
documents and 48 client result documents kept validate against `schemas/`
(0 errors).

| Run | Command | pass | fail | other |
|-----|---------|-----:|-----:|------:|
| smoke vitusdong (server and client) | `scripts/smoke.sh iec103 vitusdong` | 53 | 0 | 0 |
| smoke goiecp5 (client, against vitusdong's server) | `scripts/smoke.sh iec103 goiecp5` | 34 | 0 | 0 |
| smoke ariec103 (client, against vitusdong's server) | `scripts/smoke.sh iec103 ariec103` | 34 | 0 | 0 |
| smoke open103 (client, against vitusdong's server) | `scripts/smoke.sh iec103 open103` | 34 | 0 | 0 |
| cross-stack, unbalanced | `scripts/interop.sh iec103 vitusdong goiecp5 ariec103 open103` | 27 | 0 | 45 known bugs, 4 unsupported |

The cross-stack run pairs every client (vitusdong, goiecp5, ariec103,
open103) with the one server (vitusdong): the 9 cases of
`tests/iec103/cases.tsv` (36 outcome checks and the agreement of the
pairings), then the values (interrogation, identification, command
acknowledgement, its change of state with cause 12 and the command seen by
the next interrogation, measurands) and
2 session checks per pairing. What passed: the link start-up of all four
clients (reset of the communication unit, ArIEC103 adding a reset of the FCB,
Open103 a status of link), `connect` and `monitor` with identical documents
from all four, the clock synchronization of goiecp5, vitusdong and open103
(ASDU 6, cause 8, confirmed with the station's time), a line idle for 3 s and
the interrogation on the next connection (8 session checks), and the
termination of the interrogation with the requested scan number for every
client. The 4 unsupported are the measurands: vitusdong's server is given
none (CAPABILITIES.md). The 45 known differences are the six entries of
`tests/iec103/known-bugs.tsv`; each reproduced in this run. When entries of
both adapters match, the client's is counted (its request is the first
frame), so the command checks of ariec103 and open103 against vitusdong count
as their own bugs (7 each) and those of goiecp5 and vitusdong as vitusdong's
(14):

| Known bug | Cases it explains | Wire evidence (this run) |
|-----------|-------------------|--------------------------|
| vitusdong v0.1.0: interrogation replies with cause 11 and a 12-octet ASDU 1 | `interrogate` (2 cases × 4 clients), values.interrogation (4) | `68 14 14 68 28 01 01 81 0B 01 A0 10 02 FF FF FF FF 24 66 02 02 0B 0B 1A 23 16`: ASDU 1, cause 11, FUN 160 INF 16, DPI 2, `FF FF FF FF`, CP56Time2a; the standard's is DPI, CP32Time2a, SIN with cause 9 |
| vitusdong v0.1.0: command confirmed with ASDU 1 cause 11 / 139, no cause 12 report | 4 command cases × 2 clients (goiecp5, vitusdong), values.command-* (3 × 2) | positive: `... 01 81 0B 01 A0 10 01 FF FF FF FF ...` (cause 11, which its `Cot103` calls remote operation; IEC 103 has 11 local and 12 remote operation); DCO 3: cause 0x8B (11 with the P/N bit); 160/18, an indication the fixture gives no command, is executed; never cause 20 or 21 with the RII, never cause 12 |
| vitusdong v0.1.0: identification without COL and software id | values.identification (4) | `68 10 10 68 28 01 05 81 04 01 FF 50 4F 54 46 41 42 31 30 33 03 16`: ASDU 5, cause 4, FUN 255, INF 80, then `OTFAB103` only; a second one with INF 81, cause 5 |
| ariec103 v1.2.31-3-gec08dd7: clock synchronization with a CP32Time2a | `clock-sync` (ariec103 → vitusdong) | `68 0D 0D 68 53 01 06 81 08 01 FF 00 39 30 23 0F 00 7E 16`: five octets after FUN/INF (ms, minute, hour, 0); Iec103Server needs seven and sends no confirmation |
| ariec103 v1.2.31-3-gec08dd7: general command without the RII | 4 command cases, values.command-* (3) (ariec103 → vitusdong) | `68 09 09 68 53 01 14 81 14 01 A0 10 02 B0 16`: FUN 160, INF 16, DCO 2 and no RII (clause 7.3.2.4); go-iec60870-5's consumer suite saw `14 81 14 01 A0 63 02` and its server, which checks the length, sends no acknowledgement; Iec103Server takes the short ASDU |
| open103 887ff5a5: a command only for the typical INF of the identified function type | 4 command cases, values.command-* (3) (open103 → vitusdong) | nothing sent (error `failed`): vitusdong identifies with FUN 255, for which `CommandTrasmission` allows no INF; against a station of FUN 160 (go-iec60870-5's consumer suite) it sent 16..19 and nothing for 160/23, whose FUN column in table 17 is typical, not mandatory |

#### Not shown by the contract 2.1 run

- No server in this run follows IEC 60870-5-103 in its replies, so none of the
  case expectations that involve an interrogation, an identification or a
  command was met by any pairing: they are the contract's, derived from the
  standard, and wait for a conforming reference server (ROADMAP.md).
- Only one server: the clients agree with each other, but the server role of
  a library under test is checked against four clients and its client role
  against one deviating server.
- vitusdong is not independent of ARIEC103 (its test oracle is a copy of the
  ArIEC103 simulator), which matters for the ariec103 → vitusdong pairing.
- vitusdong is not a standard oracle for the general interrogation, commands,
  identification, measurands, common address, generic services and the
  disturbance list (server), nor for clock synchronization, generic services
  and disturbance data (client): a pass or a failure against it there is no
  evidence about IEC 60870-5-103 (issue #25; REFERENCE_STACKS.md,
  "vitusdong is not a standard oracle", and `not_a_standard_oracle` in
  versions.yaml). Its client's ASDU 6 carries FUN 0 instead of GLB (clause
  7.3.2.1), which no case fails because the server takes any function type.
- Measurands (ASDU 3/9 as class 2 data) and broadcast clock synchronization:
  no server has them in this run; generic services and disturbance data: see
  below.
- The images of the four IEC 103 adapters were built for linux/amd64 under
  emulation and answered an interrogation there (2026-11-11); the self-tests
  ran on linux/arm64 only.

### Contract 2.3: generic services and disturbance data

Run locally on 2026-11-11 (linux/arm64, `:dev` images of branch
feat/iec103-generic-disturbance), on the 16 cases of `tests/iec103/cases.tsv`
(7 of them new in contract 2.3):

| Run | Command | pass | fail | other |
|-----|---------|-----:|-----:|------:|
| smoke vitusdong (server and client) | `scripts/smoke.sh iec103 vitusdong` | 53 | 0 | 0 |
| smoke goiecp5, ariec103, open103 (clients, against vitusdong's server) | `scripts/smoke.sh iec103 <adapter>` | 34 each | 0 | 0 |
| cross-stack, unbalanced | `scripts/interop.sh iec103 vitusdong goiecp5 ariec103 open103` | 36 | 0 | 45 known-difference, 39 unsupported |

The 45 known differences are those of the contract 2.1 run (above). Of the
pass count, the generic and disturbance-list cases passed only for vitusdong
against itself, which is not evidence (below). In this harness only
vitusdong has a server, and it declares `genericServices` and
`disturbanceList` but not `disturbanceDataServer` (it cannot serve the
fixture's tags and values):

| Scenario | vitusdong → vitusdong | goiecp5, ariec103, open103 → vitusdong |
|----------|-----------------------|----------------------------------------|
| case.generic-read-1-3, -1-4-description, -not-existing; case.generic-write-1-3, -read-only; values.generic-read, values.generic-write | pass | unsupported (no generic services) |
| case.disturbance-list, values.disturbance-list | pass | unsupported (no `disturbance-list`) |
| case.disturbance-transfer, values.disturbance-transfer, values.disturbance-values | unsupported (server) | unsupported (server; open103 has the client) |

vitusdong against itself is self-interoperability, not evidence: both of its
sides share the deviations below. The independent evidence of contract 2.3 is
the consumer run of go-iec60870-5 (`iec103/interop`, 2026-11-11, the same
images): Open103's control system transferred the fixture's disturbance from
that library's protection equipment, and vitusdong's control system and
protection equipment met that library's. What it saw on the wire is in
`tests/iec103/known-bugs-consumer.tsv` (no run of the references reproduces
an entry there; `scripts/interop.sh` applies the file, and reports an entry
that does not reproduce as stale only in a run with OT Fabric's own image,
`CONSUMER_RUN=1`):

| Known bug | Wire evidence (consumer run) |
|-----------|------------------------------|
| vitusdong-generic-command-inf (client) | `15 81 2A 01 FE 00 01 01 01 03 01`: ASDU 21, cause 42, FUN 254, INF 0, RII 1, NOG 1, GIN 1.3, KOD 1; `0A 81 28 01 FE 00 01 01 01 03 01 03 02 01 C2 01`: ASDU 10, cause 40, INF 0. Table 18: 244 and 250 |
| vitusdong-generic-answer-inf (server) | `0A 81 2A 01 FE 00 01 01 01 01 01 03 02 01 E8 03` (answer to INF 244) and `0A 81 28 01 FE 00 01 01 01 02 01 16 01 01 00` (answer to INF 250: a GRC data set where figure 17 has NO 0) |
| vitusdong-disturbance-list-asdu23 (server) | `17 81 1F 01 FF 00 07 00 80 0C 00 1E 0F 09 0A 1A`: VSQ 81, FUN 255 (the order had 160), SOF 80 for TP |
| vitusdong-sof-bits (client) | the station's `17 01 1F 01 A0 00 07 00 01 0C 00 1E 0F A9 0A 1A` (SOF 01: TP) reported as `tp: false` |
| vitusdong-disturbance-procedure (client) | `18 81 1F 01 FF 00 01 01 07 00 00` (TOO 1), ASDU 26, then `19 81 1F 01 FF 00 40 01 07 00 00` (ASDU 25 TOO 64) and `18 ... 02 01 07 00 00` (TOO 2); the station ends the transfer at TOO 64 and answers TOO 2 with `1F 81 1F 01 FF 00 22 01 07 00 00` (TOO 34); the client waits for ASDU 27 and fails |
| open103-asdu30-nfe (client) | the whole procedure ran (TOO 1, 2, 16, ASDU 25 TOO 68, TOO 8 and TOO 66 for ACC 1 and 2, TOO 64); the description, the four tags with their positions and the ratings of both channels arrived as in the fixture, but only values 0..24 of channel 1 are where they belong (25..39 and all of channel 2 stored at a wrong index: NFE read through an unpacked struct) |

Not shown: a generic read of headings, a group or a directory (INF 240, 241,
243), the general interrogation of generic data, writes with confirmation
or abort, aborts of a disturbance transfer, more than one record. No harness
server serves the fixture's disturbance values, so `disturbance-transfer`
has no pairing inside the harness.

### Other deviations seen on the wire

Not in known-bugs.tsv because no case fails on them against the reference
server, which accepts them; a strict station would not:

- vitusdong's client sends ASDU 6 with FUN 0 (the standard: 255):
  `68 0F 0F 68 53 01 06 81 08 01 00 00 39 30 23 0F 09 0A 1A AC 16`.
- vitusdong's server answers a generic write to the read-only entry 1.1 with
  GRC 7 where the fixture's station answers 8 (data
  `010101010116010107`): seen only when vitusdong's own pairing was compared
  with OT Fabric's own image (contract 2.3, 2026-11-12), and covered there by
  `vitusdong-generic-command-inf`.
- The ArIEC103 slave simulator (not an image; run over TCP for the survey)
  answers a request of the status of link with ACK, ends every interrogation
  with SCN 0, sends measurands as ASDU 9 with one value and a stray octet, and
  identifies with cause 3, FUN 100, INF 2 and 24 characters
  (REFERENCE_STACKS.md).

## IEC 60870-5-104

The five adapters of iec104-interop v0.6.0, rebuilt here under the new
names (entrypoint, readiness path, `standard` in capabilities); protocol
code unchanged. Released from this repository since v0.1.0; status in
versions.yaml: experimental.

| Run | Command | pass | fail | known bug | unsupported |
|-----|---------|-----:|-----:|----------:|------------:|
| smoke lib60870 | `scripts/smoke.sh iec104 lib60870` | 55 | 0 | 0 | 0 |
| smoke openmuc | `scripts/smoke.sh iec104 openmuc` | 55 | 0 | 0 | 0 |
| smoke wendy512 | `scripts/smoke.sh iec104 wendy512` | 51 | 0 | 0 | 0 |
| smoke cbsigma | `scripts/smoke.sh iec104 cbsigma` | 59 | 0 | 0 | 0 |
| smoke part5 | `scripts/smoke.sh iec104 part5` | 49 | 0 | 0 | 0 |
| cross-stack, 5 × 5 pairings | `scripts/interop.sh iec104 lib60870 openmuc wendy512 cbsigma part5` | 3071 | 0 | 44 | 583 |

The smoke counts differ per adapter because the checks of TLS, security and
redundancy run only for images that declare those features. "unsupported"
are cases a pairing skips because one side does not declare the feature;
they are not passes.

### Known upstream defects

| Stack | Version | Defect | Evidence |
|-------|---------|--------|----------|
| OpenMUC j60870 | 1.8.0 | Cannot decode C_RD_NA_1 and closes the connection when it receives one | reproduced in this run (44 known-difference outcomes, every pairing with openmuc on a read); `tests/iec104/known-bugs.tsv`; https://github.com/gythialy/j60870/pull/75 |

Carried over from iec104-interop, where it was first found; this run
confirms it still reproduces with the same pin.

## OT Fabric's own images

`iec<std>-otfabric` (own/go-iec60870-5, go-iec60870-5 v0.6.0 at `40002fc`,
not references: `independent: false`) against the references of
iec60870-5-interop v0.4.0, `make -f own/go-iec60870-5/Makefile images smoke-all
interop-all VERSION=v0.4.0`, locally on linux/arm64 (Docker for macOS),
2026-11-12. The cross-stack runs are gated (`GATE=otfabric`): only the
pairings with the own image, in both roles; the references among themselves
are the runs above. None of this is independent evidence for go-iec60870-5;
it shows that the images keep the contract and agree with the references.

| Standard | Smoke | Cross-stack |
|----------|-------|-------------|
| IEC 101 | 48 pass unbalanced, 48 balanced | unbalanced 830 pass, 0 fail, 27 unsupported; balanced 759 pass, 0 fail, 64 known-difference (`digitalpetri-balanced-server-no-link-reset`) |
| IEC 102 | 115 pass | 73 pass, 0 fail: gisce and otfabric clients against the otfabric station (17 cases, agreement, 22 value checks). The first IEC 102 run here against a station that is not the scripted meter |
| IEC 103 | 52 pass | 120 pass, 0 fail, 40 known-difference, 35 unsupported. With a station other than vitusdong the entries of `tests/iec103/known-bugs-consumer.tsv` reproduce (vitusdong client and server: generic INF, ASDU 23, SOF bits, disturbance procedure; Open103 ASDU 30 NFE) |
| IEC 104 | 59 pass | 1534 pass, 0 fail, 9 known-difference (`openmuc-read-command`), 159 unsupported (features the references lack); secure, TLS, file and redundancy cases ran against otfabric and cbsigma |

The library's own interop suites (go-iec60870-5 v0.5.0, `go test -tags
interop`) with the own image in place of a reference passed as well: IEC 101
all three tests, IEC 102 18 of 18, IEC 103 4 tests and 38 subtests, IEC 104
175 tests and subtests.
