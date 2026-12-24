# iec60870-5-interop Releases

## How a release is made

1. Write the notes of the version below and set `interop_version` in `versions.yaml` to it, in the same change. `make validate` (and CI) fails when RELEASE.md has no notes for `interop_version`.
2. `make ci` on the commit to release.
3. Push the tag `vX.Y.Z`, or run the Release workflow (bump from the latest tag). It builds every image natively on amd64 and arm64, runs the smoke and cross-stack self-tests on each, pushes `<image>:vX.Y.Z-<arch>`, joins them into the multi-arch `<image>:vX.Y.Z` and publishes the GitHub release with `manifest.json` (image digests), `versions.yaml` and `checksums.txt`.

The notes are everything after the heading `## vX.Y.Z` up to the next line
that is exactly `---` (`scripts/release-notes.sh vX.Y.Z` prints it): one
section per version, newest first, each ending with a `---` line.

| What changed | Version |
|--------------|---------|
| Contract or fixture format changed incompatibly | major |
| New standard, operation, behaviour, fixture, adapter or document field | minor |
| Upstream pin, base image or bug fix with unchanged contract | patch |

---

## v0.9.1

**Date:** 2026-12-24
**Previous release:** v0.9.0

### Changed

- digitalpetri/iec60870 `a94e5c8` (was `97e2c38`). Its balanced station resets the controlling station's link before it sends user data ([digitalpetri/iec60870#67](https://github.com/digitalpetri/iec60870/pull/67)), so the 64 known differences `digitalpetri-balanced-server-no-link-reset` of the balanced IEC 101 run are passes, and the entry in `tests/iec101/known-bugs.tsv` is gone. Netty 4.1.142.Final comes with it.
- riclolsen/go-iecp5 v0.7.1 (was v0.5.1), the IEC 103 client. v0.7.0 adds an IEC 103 station, which the adapter does not use.
- The base and tool images at their current digests (versions.yaml).
- Own image module (`own/go-iec60870-5`, not part of this release): go-iec60870-5 v0.25.1 (was v0.25.0).
- The contract, the fixtures and the cases are unchanged, as are the other references.

### Fixed

- `scripts/smoke.sh`: the check that a server prints only JSON Lines could pass over a line that is not JSON, when `grep -q` ended the pipe before its writer (with `pipefail`).

---

## v0.9.0

**Date:** 2026-12-15
**Previous release:** v0.8.1

Wider coverage of the four standards with the operations the contract
already has, two adapter fixes it found, and contract 2.4 (one IEC 103
feature).

### Added

- IEC 104, 28 cases (`tests/iec104/cases.tsv`):
  - C_DC_TA_1 and C_SE_TA_1;
  - deactivation of C_DC, C_SE_NC and a time-tagged C_SC;
  - SBO of C_RC, and C_RC state 3 refused;
  - the originator address on a command;
  - cause 46 on C_SC, C_CI, C_CS, C_TS and C_RD;
  - the broadcast address on C_CI and C_CS;
  - QCC 1 and 197 and QOI 37 refused;
  - a read of every monitor type and of quality points;
  - a command address refused on a read, and IOAs 70000 and 16777215.
- IEC 104, 3 feature cases (`tests/iec104/feature-cases.tsv`): only the station sends test frames, only the client does, and a client whose w exceeds the station's k acknowledges on t2 (clauses 5.1, 5.2, 5.5).
- IEC 101, 32 cases in both link modes (`tests/iec101/cases.tsv`):
  - reads of every monitor type and of a command address;
  - refused commands: wrong type at the address, C_RC states 0 and 3, C_DC state 0, a foreign common address;
  - SBO of C_RC, C_SE_NA and C_SE_NB; deactivation of C_SE_NC; QL 1;
  - the broadcast address on C_CI and C_CS, and QCC 1 refused;
  - the originator address on a command;
  - link addresses 0, 254 and 65534;
  - the field-size sets 0/2/2/3 and 1/1/1/3, and an idle hold at 0/1/1/2 and 2/2/2/3.
- IEC 102:
  - the fixture's record address 21 holds daily absolute totals only, so C_CI_NU_2 is refused with cause 14;
  - the quality bits CA (64) and CY (32) are set on record 11 and record 21;
  - 7 cases: cause 14, daily periods, a one-minute range (the bounds are inclusive), a stored-tariff range on one billing period's end, a range with no stored record (cause 18), and cause 16 on read-time and on the REE login;
  - value checks of record 21, the inclusive range, and the SU bit: a summer time set with C_CS_TA_2 is read back with the SU that was set.
- IEC 103, 7 cases:
  - OFF to the ON-only 160/19, DCO 0, and 160/68 (not used in the control direction), each refused with cause 21;
  - RII 255 and SCN 255;
  - the global common address 255 on a general interrogation and a clock synchronization (clause 7.2.4, the station's reading).

### Changed

- Container contract 2.4: IEC 103 capability documents have the feature `unbalancedCommonAddress`. A client that cannot send a common address other than its link address declares it false and refuses an explicit `--common-address` that differs with a usage error. The two global-address cases need it. open103 declares it false: IEC8705103Manager is made with one address. The other IEC 103 images declare it true.
- `own/go-iec60870-5` on go-iec60870-5 v0.25.0. The IEC 102 station answers C_TI_NA_2 through `Config.SystemTime` with the time b last set, SU and IV included, as the fixture says. Before, it reported SU 0.

### Fixed

- `iec101-lib60870` and `iec104-lib60870`: a clock synchronization to the broadcast address is confirmed with the station's common address, as every other answer is (docs/FIXTURES.md, "Answers always carry `CA`"). Before, the confirmation mirrored 255 or 65535.
- `iec102-gisce`: a REE login refused with a cause 13..18 (another common address: cause 16) is the error `login-refused`, as the contract says. Before, it was `negative-confirmation`; only the P/N bit gave `login-refused`.
- `iec103-open103`: an explicit `--common-address` other than the link address is a usage error, as the contract requires. Before, it was silently sent to the link address.

### Results

CI on the branch (linux/amd64, `:dev` images): every smoke run, every cross-stack run and the codec check pass, 8071 pass and 0 fail in the self-test documents (750 unsupported, 269 known-difference). Locally, against go-iec60870-5 v0.25.0's own images: IEC 102 215 pass and 0 fail (gisce, SU read-back included); IEC 103 212 pass, 0 fail, 37 unsupported and 52 known-difference (the existing waivers). The self-test now takes about 62 minutes on amd64 and 90 on arm64, so the build jobs of CI and of the Release workflow allow 120 minutes (75 and 60 before).

---

## v0.8.1

**Date:** 2026-12-14
**Previous release:** v0.8.0

### Fixed

- Maven builds (`iec101-digitalpetri`, `iec104-openmuc`) fetch Maven Central through a mirror (#32): `adapters/maven-settings.xml` mirrors `central` to the build argument `MAVEN_MIRROR`, by default Google's mirror of Maven Central (`https://maven-central.storage-download.googleapis.com/maven2`), as base images come from `mirror.gcr.io`. On 2026-12-14 Maven Central answered every request of two consecutive CI builds with 429 for over an hour, past the resolver retries of v0.7.1, and the amd64 job ran into its timeout. Dependencies stay pinned by version and checksum-verified; the retries stay. The jars in the images are the same.

### Changed

- Codec check: the waivers of `tests/codec/known-differences.tsv` link the upstream issues [roboplc/iec60870-5#2](https://github.com/roboplc/iec60870-5/issues/2), [#3](https://github.com/roboplc/iec60870-5/issues/3) and [#4](https://github.com/roboplc/iec60870-5/issues/4) (fixes proposed in #5, #6 and #7) in place of the lines of the pinned source; docs/COMPATIBILITY.md links them, tracked in #30 (#31). No waiver, pattern or result changes.

### Results

CI on the commits of #32 and #31 (linux/amd64 and linux/arm64, `:dev` images): every smoke run, every cross-stack run and the codec check pass. `make smoke-iec104-openmuc` (55 pass) and `make smoke-iec101-digitalpetri` in both link modes (48 pass each) on images built `--no-cache` through the mirror. The contract is unchanged (2.3).

---
## v0.8.0

**Date:** 2026-12-14
**Previous release:** v0.7.1

### Added

- Codec check (docs/CODEC_CHECK.md): codecs without a station, checked ASDU by ASDU against the frames of the IEC 101 and IEC 104 stations. `scripts/frame-relay.py` records the frames of every cross-stack case; the codec decodes each ASDU the server sent and must agree with the reference client's document, and encodes the client's document and must produce the server's octets (day of week and summer-time bit of CP56Time2a excepted). Results go into results.json as `<standard>[.<link mode>].codec.<case>`; `tests/codec/known-differences.tsv` lists what a codec is known to get wrong (a known difference, never a pass; an entry that no longer shows fails the run). `make images-codec`, `make codec`, and a "Codec check" CI job (amd64).
- First codec: [roboplc/iec60870-5](https://github.com/roboplc/iec60870-5) `ba53218f` (Rust, crate 0.2.1), through the MIT tool `codec/roboplc`. Under the Bohemia Automation License (free for testing and education), so the image is built in CI only and never published. Three known differences, each with the line of the pinned source:
  - IEC 104 decoding reads the P/N and test bits of the cause of transmission swapped (IEC 60870-5-101:2003 7.2.3); IEC 101 decoding and both encoders are right.
  - The test sequence counter of C_TS_TA_1 is decoded and encoded most significant octet first.
  - The double command state is decoded from one bit of the DCO, not two: 3 decodes as 1, 2 as 0 (IEC 101 and 104).

### Results

`make codec` on 2026-12-13 (linux/arm64, `:dev` images), client lib60870, every station a server: 444 pass, 0 fail, 55 known-difference, 20 unsupported (file transfer, which roboplc does not model), 51 not-tested (cases without an ASDU to compare). IEC 104, five servers: 108 pass, 49 known-difference; IEC 101 unbalanced: 165 pass, 3 known-difference; balanced: 171 pass, 3 known-difference. The contract is unchanged (2.3); no published image changes.

---

## v0.7.1

**Date:** 2026-12-13
**Previous release:** v0.7.0

### Changed

- Go 1.27.5 (was 1.27.4): the `golang:1.27.5-trixie` base image by digest for the five Go adapters and `own/go-iec60870-5`, and the toolchain of the govulncheck CI job. govulncheck on Go 1.27.4 reports GO-2026-7038 (excessive memory use from unused JSON errors in `encoding/json`, fixed in 1.27.5), reached from `adapters/iec101/cbsigma`; the scheduled CI runs failed on it from 2026-12-11.
- `iec103-goiecp5`: riclolsen/go-iecp5 v0.5.1 (was v0.5.0; [#27](https://github.com/otfabric/iec60870-5-interop/issues/27)): security-event session ids, dispatchers drained at shutdown, reconnect delays that can be interrupted, peer-cache expiry. The cs103 client sends the same frames.
- `own/go-iec60870-5`: go-iec60870-5 v0.23.1 (was v0.23.0; no code change).
- otfabric/engineering policy 1.11 (was 1.9): `.otfabric/policy.yaml`, the policy workflow (`otfabric-policy@v1.11.2`) and AGENTS.md. Policy 1.10 and 1.11 add no rule that applies to the interoperability profile; `otfabric-policy check` passes every static rule.

### Fixed

- Maven builds (`iec101-digitalpetri`, `iec104-openmuc`) retry a 429 or 503 from Maven Central up to 8 times, 15 s apart and honouring Retry-After (`MAVEN_ARGS`, Maven resolver 1.9.27), before `scripts/retry.sh` repeats the whole build. On 2026-12-10 Maven Central answered every one of the five attempts of a CI build with 429, the resolver's own 3 retries 5 s apart included.
- `own/go-iec60870-5` tests: the IEC 102 test server waited for the ready file and then read the ready event at once, though the contract does not order the two (failed in CI on 2026-12-10: `first event []`); it now waits for both. The IEC 104 stray-station test sent on the group's second connection before the client had opened it (`index out of range`); it now waits for that connection. Each passes 20 and 40 runs in a row, and the module passes `go test -race -count=5`.
- `scripts/test_check_versions.py`: the govulncheck Go version case matches the pinned version by pattern.

### Results

`make ci` on 2026-12-13 (linux/arm64, `:dev` images): every smoke run and every cross-stack count is the same as for v0.7.0 (IEC 101 1064 pass and 45 unsupported unbalanced, 913 pass and 64 known-difference balanced; IEC 103 36 pass, 45 known-difference, 39 unsupported; IEC 104 3071 pass, 44 known-difference, 583 unsupported; 0 fail). `reports/` holds that run: 5857 pass, 0 fail, 667 unsupported, 153 known-difference; 13 capability documents and 2590 client result documents, 0 schema errors.

---

## v0.7.0

**Date:** 2026-12-09
**Previous release:** v0.6.1

### Added

- versions.yaml: `not_a_standard_oracle` on `iec103-vitusdong`, the procedures for which its server (general interrogation, general command, identification, measurands, common address, generic services, disturbance list) and its client (clock synchronization, generic services, disturbance list and transfer) answer or ask in ways of their own, not those of IEC 60870-5-103:1997. A pass or a failure against it there is evidence of interoperability with vitusdong only, not about the standard ([#25](https://github.com/otfabric/iec60870-5-interop/issues/25), reported by @MatthewReed303). docs/REFERENCE_STACKS.md, "vitusdong is not a standard oracle", gives the clause, what vitusdong does and the known bug of each, checked in the IEC 103 text and in vitusdong's source at the pinned commit. Two deviations not listed before: measurands as a raw 16-bit value instead of an MEA (clause 7.2.6.8), and generic reply code 7 (too many commands) for a write to a read-only entry, where clause 7.2.6.36 has 8. The common address is recorded as an interpretation: clause 7.2.4 does not say how a station treats another common address. Its client's clock synchronization with FUN 0 instead of GLB (clause 7.3.2.1) fails no case. The fixes of vitusdong/iec103-dotnet#10 (issue [#7](https://github.com/otfabric/iec60870-5-interop/issues/7)) are not released yet; the marking is lifted when a release with them is pinned.

### Changed

- Upstream pins ([#11](https://github.com/otfabric/iec60870-5-interop/issues/11)):
  - `iec101-digitalpetri`: digitalpetri/iec60870 `97e2c38` (was `33e52b3`); dependency updates (Netty 4.1.141, Bouncy Castle 1.87) and test changes only, no change in the library's sources; SLF4J stays 2.0.20.
  - `iec103-ariec103`: masarray/ARIEC103 `41c42800` (v1.2.31-5; was `ec08dd73`); documentation commits only. The known bugs move to the new version, their source lines unchanged.
  - `iec103-goiecp5`: riclolsen/go-iecp5 v0.5.0 (was v0.4.7): security-event reporting (package `secevent`, GPL-3.0 like cs103, now in THIRD_PARTY_NOTICES.md), and a TCP server transport that turns away a second connection; the cs103 client the adapter drives sends the same frames.
  - Base images by digest: `debian:trixie-slim`, `eclipse-temurin:25-jre-noble`, `golang:1.27.4-trixie`, `python:3.12-slim-bookworm`, and the tool image `python:3.12.16-slim`.
- `scripts/test_check_versions.py`: the tool-image cases match the pinned digest by pattern, so a bump of the image no longer breaks them.

`make ci` on linux/arm64: every smoke run and cross-stack count is unchanged (5857 pass, 0 fail, 667 unsupported, 153 known-difference over all four standards); `reports/` holds the run. go-iec60870-5's IEC 101 and IEC 103 interop suites (main) passed against the `:dev` images, with this version's known-bugs files: a consumer moving to v0.7.0 has to take the new files, because the ARIEC103 entries now name v1.2.31-5-g41c4280.

---

## v0.6.1

**Date:** 2026-12-04
**Previous release:** v0.6.0

### Changed

- The IEC 104 wendy512 adapter's `go.mod` declares `go 1.26.0` (was `go 1.23`), the organisation's Go floor from otfabric/engineering policy 1.9 (GO-001); the other Go adapters and `own/go-iec60870-5` already declared 1.26.0. The adapter was already built with Go 1.27.4 (`golang:1.27.4-trixie`, by digest); only the language version and the default `GODEBUG` settings of its binary follow the new directive. Its sources, upstream pins and `go.sum` are unchanged; `go mod tidy` changes nothing else, and `go build` and `go vet` pass (the adapter has no Go tests).
- otfabric/engineering policy 1.9: `.otfabric/policy.yaml`, the policy workflow (`otfabric-policy@v1.9.0`) and AGENTS.md (was 1.7).

The reference images keep their implementation pins; they are rebuilt and published as `v0.6.1`.

---

## v0.6.0

**Date:** 2026-11-15
**Previous release:** v0.5.0

### Changed

- versions.yaml: every implementation records `published` (true for all thirteen) and the hash of its source: `module_sum` (the `go.sum` hash) for the Go modules, wendy512's engine included; `source_sha256`, the SHA-256 of the GitHub archive of the pinned commit, for lib60870-C, digitalpetri, gisce, vitusdong, ARIEC103 and Open103 (the build still fetches the commit with git and checks it); `artifact_sha256` of the j60870 1.8.0 jar and `gson_sha256` of the Gson 2.14.0 jar from Maven Central (recorded; the build does not check them yet). The `iec104-openmuc` entry says why it has no revision.
- `scripts/check-versions.sh` fails when a value it looks for is not found in the build files (it passed on an empty one), when the IEC 101 and IEC 104 lib60870 pins are missing on either side, when `published` disagrees with the Makefile's published images or `images`, when a `module_sum` disagrees with `go.sum`, when an implementation has no source hash, and when a tool image or the govulncheck job of `ci.yml` disagrees with `versions.yaml`. Eleven cases in `scripts/test_check_versions.py`.
- The tooling is pinned by version and digest: shellcheck v0.11.0, Python 3.12.16-slim, binfmt qemu-v10.2.3 and BuildKit v0.34.2 in the Makefile, recorded in `versions.yaml` `tooling`. jsonschema is installed as `jsonschema==4.26.0` with its dependencies from `scripts/requirements.txt` (`--require-hashes`), in the workflows and in the Python container of `make validate` and `make documents`, where it was unpinned.
- CI job **govulncheck (Go modules)**: govulncheck v1.9.0, with Go 1.27.4 (the golang base image), on the five Go adapters and `own/go-iec60870-5`.
- The five Go adapters and `own/go-iec60870-5` build on `golang:1.27.4-trixie` (was 1.27.2), and `GO_VERSION` of CI follows it: the new govulncheck job reports GO-2026-6809 (crypto/x509, fixed in Go 1.27.3) on the goiecp5 adapter's TLS client with 1.27.2. versions.yaml, THIRD_PARTY_NOTICES.md and `scripts/check-versions.sh` carry the same version and digest.
- `CONSUMER_RUN=1` (`scripts/lib.sh`, set by `own/go-iec60870-5/Makefile`): in a run with OT Fabric's own image, an entry of `tests/<standard>/known-bugs-consumer.tsv` that does not reproduce is stale, like an entry of `known-bugs.tsv`; without it the entries are never stale, as before. The judgement of known bugs is `judge_known_bugs` in `scripts/lib.sh`; four cases in `scripts/test_write_results.py`.

### Docs

- README: the IEC 104 images are released since v0.1.0 (smoke and the 5 × 5 cross-stack run passed); docs/COMPATIBILITY.md likewise. The stale openmuc note in versions.yaml is gone. SECURITY.md lists every bundled implementation and says how each kind of source is verified and that the tooling is pinned. CONTRIBUTING.md, TESTING.md and own/go-iec60870-5/README.md name the new fields, the govulncheck job and `CONSUMER_RUN`.

The reference images keep their implementation pins; the Go adapters are built with Go 1.27.4. All are rebuilt and published as `v0.6.0`.

---

## v0.5.0

**Date:** 2026-11-12
**Previous release:** v0.4.0

### Added

- OT Fabric's own stack behind the contract (ADR-0012): `own/go-iec60870-5/`, one Go module with a main package per standard, and the images `ghcr.io/otfabric/iec60870-5-interop-<standard>-otfabric` for IEC 101, 102, 103 and 104, each with both roles. They are built from the latest go-iec60870-5 release (no pin here) by the manual workflow **Own stack (go-iec60870-5)** (`own-go-iec60870-5.yml`), tested with the self-tests and references of the latest harness release on amd64 and arm64, and published as `:<go-iec60870-5 version>` and `:latest` from `main` only. Not references: `independentEngine` false, not in this release or `manifest.json`. `iec102-otfabric` is the first IEC 102 controlled station of the harness. See own/go-iec60870-5/README.md for how each differs from the references.
- IEC 102 cross-stack run: `scripts/interop.sh iec102 <adapters>` with `tests/iec102/cases.tsv` (17 operations) and `scripts/interop-iec102.sh` (value checks against the fixture, set-time read back, the station's events), for any image with a station. The smoke test of an IEC 102 image with a server checks the server section of the contract (usage errors, invalid fixtures, ready and stopped events, the image's own client against its station, one-octet sizes when listed); the meter checks still run for every client.
- `GATE=<adapter>` (`scripts/lib.sh`): the cross-stack runs only the pairings with that adapter; a waiver of another adapter that does not reproduce is then not stale.
- CI job **Own stack module**: gofmt, go vet and `go test -race` of `own/go-iec60870-5` on its go.mod starting point.

### Changed

- `scripts/interop.sh` applies `tests/<standard>/known-bugs-consumer.tsv` like `known-bugs.tsv`, but never reports one of its entries stale: they reproduce only against a station or control system other than the references, as the own IEC 103 image now is. The IEC 103 entries name the role they apply to (`vitusdong@client`, `vitusdong@server`, `open103@client`); a consumer that matches adapter names exactly strips the role.
- Contract 2.3, wording only: the IEC 102 section says the own image has a server and that a station's events may come when the controlling station fetches the answer.
- versions.yaml: `own_implementations.otfabric`; `interop_version` 0.5.0. The `iec103-goiecp5` comments in versions.yaml and the Makefile say it is published (since v0.2.1), as docs/REFERENCE_STACKS.md does.
- AGENTS.md rule 1 names `own/go-iec60870-5/` and its workflow as the one exception; README, THIRD_PARTY_NOTICES.md, docs/CAPABILITIES.md and docs/COMPATIBILITY.md describe the own images.

### Verified

See docs/COMPATIBILITY.md ("OT Fabric's own images"). Locally on linux/arm64 (Docker on macOS), 2026-11-12, go-iec60870-5 v0.5.1 against the v0.4.0 references, gated: IEC 101 smoke 48 + 48, cross-stack 830 pass unbalanced and 759 pass with 64 known-difference balanced; IEC 102 smoke 115, cross-stack 73; IEC 103 smoke 52, cross-stack 120 pass with 40 known-difference; IEC 104 smoke 59, cross-stack 1534 pass with 9 known-difference; 0 fail. Without the own image nothing changed: IEC 103 references 36 pass, 0 fail, 45 known-difference, 39 unsupported; gisce smoke 61 pass.

---

## v0.4.0

**Date:** 2026-11-12
**Previous release:** v0.3.0

### Added

- Image `iec101-digitalpetri`: digitalpetri/iec60870 at commit `33e52b36` (no release, 0.1.0-SNAPSHOT; EPL-2.0, Java), the third IEC 101 reference and the first not debugged against lib60870-C. The library's own TcpIec101Client and TcpIec101Server (its FT 1.2 link over Netty, no bridge), built from the pinned commit in a multi-stage Dockerfile; unbalanced and balanced, client and server, every field size. The station answers the fixture in the library's raw-ASDU hook. In an unbalanced link the library queues a spontaneous ASDU in class 1 and every other cause in class 2, served from its own thread, so the station queues a command's report and its termination only once the ASDU before has left the line (bounded wait): confirmation, report, termination stay in that order whatever the controlling station polls. Status validated.
- Container contract 2.3 (docs/CONTAINER_CONTRACT.md, "Field sizes"): IEC 101 capability documents list the field sizes the image takes (`linkAddressSizes`, `cotSizes`, `caSizes`, `ioaSizes`; another is a usage error), the server's `ready` event reports them (`linkAddressSize`, `cotSize`, `caSize`, `ioaSize`), and the feature `unbalancedCommonAddress` says whether an unbalanced client sends a request with a common address other than its link address. lib60870 and cbsigma take every size and have the feature; digitalpetri takes every size and has not.
- 33 IEC 101 cases with field sizes other than the defaults, `case.fields-<sizes>.*` in `tests/iec101/cases.tsv`: 2/2/2/3, 1/2/1/3 and 2/1/2/2 (link address, cause, common address, object address) in both link modes and 0/1/1/2 (no link address field) in balanced mode, including the broadcast common address 65535, 255 as an ordinary address, a link address of 300 and an object address of 70000. `scripts/interop.sh` gives a case's link flags to its server as well and skips a pairing that does not declare a size (or `unbalancedCommonAddress` where needed) as unsupported.
- `tests/iec101/known-bugs.tsv`: an entry may name a role (`<adapter>@server`) and, for the serial standards, match the link mode (the regex sees the operation followed by ` --link-mode <mode>`). First entry: a balanced digitalpetri station sends user data without initializing its own primary direction (docs/COMPATIBILITY.md).
- The smoke test of an IEC 101 image checks the size lists, a size the image does not list (usage error), and the sizes in the `ready` event.
- IEC 103 generic services and disturbance data (contract 2.3, docs/CONTAINER_CONTRACT.md, "IEC 103 generic services and disturbance data"): the client operations `generic-read` (ASDU 21, INF 244), `generic-write` (ASDU 10, INF 250), `disturbance-list` (TOO 24) and `disturbance-transfer` (the whole procedure of clause 7.4.7); `generic`, `disturbances` and `disturbance` in results; confirmations with causes 40 to 43; the features `genericServices`, `disturbanceList`, `disturbanceData`, `disturbanceDataServer`; `generic` entries and a disturbance record (FAN 7, four tags, two channels of 40 values) in the IEC 103 fixture. Seven cases in `tests/iec103/cases.tsv`, five value checks. Per pinned source: vitusdong implements both as master and slave (its server generates its own samples, so it does not declare `disturbanceDataServer`); Open103 implements the disturbance transfer as master (through a shim, `DisturbanceData` has no return for types 23 to 30); ARIEC103 and go-iecp5 cs103 implement neither (declared unsupported).
- `tests/iec103/known-bugs-consumer.tsv`: six upstream bugs (vitusdong generic INF, ASDU 23 VSQ/FUN/SOF, SOF bits, disturbance procedure; Open103 ASDU 30 NFE) that no pairing of this harness shows, seen on the wire against a consumer's station or control system (docs/COMPATIBILITY.md). `scripts/interop.sh` does not read it; consumers apply it with `known-bugs.tsv`.

### Changed

- `adapters/iec101/digitalpetri/` is EPL-2.0, the library's licence, not GPL-3.0-or-later like the other adapters: digitalpetri/iec60870 has no Secondary License notice, so it cannot be combined with GPL code (AGENTS.md rule 6 names the exception, THIRD_PARTY_NOTICES.md). `licenses/EPL-2.0.txt` added.
- `schemas/capabilities.schema.json`: `cotSizes` and `ioaSizes` added, `linkAddressSizes` and `caSizes` extended to IEC 101 (`linkAddressSizes` 0 for IEC 101 only); an IEC 101 document requires the four size lists and the features `unbalancedMode`, `balancedMode`, `distinctBalancedAddresses` and `unbalancedCommonAddress`.
- `schemas/client-result.schema.json`: the `generic`, `disturbances` and `disturbance` parts of IEC 103 results.
- `fixtures/schema/iec60870-5-103-fixture.schema.json`: the optional `generic` entries and `disturbances` records; `scripts/validate-fixtures.py` checks them (unique GIN, value of the declared type and size; unique FAN, tags in order with the initial states at position 0, channels in ascending ACC with one NOE). `schemaVersion` stays `"1.0"`: the parts are optional, so every fixture of 1.0 is still valid.
- `scripts/interop-iec103.sh`: the value checks of contract 2.3 (generic read and write, disturbance list, transfer and values).
- `scripts/check-versions.sh`: the pins of `iec101-digitalpetri` (version, revision, Maven and JRE digests, gson and slf4j), and that both stages of its Dockerfile pin the same revision.

### Verified

See docs/COMPATIBILITY.md (IEC 60870-5-101 and IEC 60870-5-103). Locally on linux/arm64 (Docker on macOS), 2026-11-11. Nothing ran on amd64 or in CI.

- IEC 101, contract 2.3, three stacks: smoke 48 pass per image and link mode; cross-stack unbalanced 1064 pass, 0 fail, 45 unsupported; balanced 913 pass, 0 fail, 64 known-difference (cbsigma client against digitalpetri server).
- IEC 103, contract 2.3: smoke 53 (vitusdong), 34 each (goiecp5, ariec103, open103); cross-stack 36 pass, 0 fail, 45 known-difference, 39 unsupported. The generic and disturbance-list cases pass only for vitusdong against itself, which is not evidence; no harness server serves the fixture's disturbance values.

---

## v0.3.0

**Date:** 2026-11-11
**Previous release:** v0.2.1

### Added

- Container contract 2.2 (docs/CONTAINER_CONTRACT.md, section IEC 102): IEC 60870-5-102 over the FT 1.2 stream on one TCP connection, port 2401, unbalanced only, the integrated total station (meter) as server and the controlling station as client. Link address and common address (measuring point address) of two octets by default (`--link-address-size`, `--ca-size`; `linkAddressSizes`, `caSizes` in capability documents), `--profile standard|ree` and `--access-key`: with the REE profile a session (C_AC_NA_2, C_FS_NA_2) around every operation, reported as `session: {login, logout}`, and the error `login-refused`. Client operations `connect`, `read-totals` (C_CI_NT_2 absolute / C_CI_NU_2 incremental: `--kind`, `--record`, `--from`, `--to`, `--first`, `--last`), `read-time` (C_TI_NA_2), `read-product` (C_RD_NA_2), and of the REE profile `set-time` (C_CS_TA_2, `--time`) and `read-tariff` (C_TA_VC_2 / C_TA_VM_2, `--register`, `--from`, `--to`). ASDU documents of IEC 102: `record`, the station's local times a and b with `su` and `timeInvalid`, integrated totals with the quality octet, product identification, tariff records; confirmations with the refusal causes 13..18; the server events of IEC 102; the features `integratedTotals`, `readTime`, `setTime`, `productIdentification`, `tariffInformation`, `reeSession`.
- `fixtures/iec102/baseline` (an electricity meter: measuring point address 1, access key 7, a clock that stands still until set, three hourly periods of six integrated totals on record 11 as absolute values and as increments with quality bits set, tariff information of register 134: two records of current and two of stored values) with its own schema, `fixtures/schema/iec60870-5-102-fixture.schema.json`, and rules in `scripts/validate-fixtures.py`; docs/FIXTURES.md, "IEC 102", defines the station behaviour and the causes of refusal.
- Image `iec102-gisce`: gisce/iec870ree v0.14.1 (`993242da`, AGPL-3.0, Python), the controlling station of the Spanish REE profile, client only. The library is fetched by commit and shipped as source; its dependencies (bitstring 3.1.5, six, pytz, python-dateutil) are installed by version and hash; the adapter gives it a TCP transport of its own. Status experimental: there is no open IEC 102 controlled station, so there is no cross-stack run.
- `scripts/smoke-iec102.sh` and `make smoke-iec102`: the contract surface and every operation against `tests/iec102/meter.py`, a scripted meter written in this repository from the contract and the fixture. **It is not an independent implementation of IEC 102**: a pass shows that the image keeps the contract and reads the fixture's values, not that either is right about IEC 102. `tests/iec102/known-bugs.tsv` (empty).
- The client result and capability schemas take the IEC 102 fields.

### Changed

- `make` exports `BASE_REGISTRY` to the scripts (the scripted meter's Python image comes from it, as the base images of the builds do).

### Verified

Locally on linux/arm64 (Docker on macOS), 2026-11-11: smoke of `iec102-gisce` against the scripted meter, 61 pass, 0 fail; its 18 client result documents and its capability document validate against `schemas/`. IEC 101 (both link modes) and IEC 103 smoke unchanged. Nothing ran on amd64 or in CI.

---

## v0.2.1

**Date:** 2026-11-11
**Previous release:** v0.2.0

- Publishes `iec103-goiecp5` (riclolsen/go-iecp5 v0.4.7 cs103, client),
  validated in v0.2.0 but held back then: its LICENSE file says LGPL-3.0,
  its README and file headers GPL-3.0; either allows the GPL-3.0-or-later
  image, and the maintainer decided to publish it. `UNPUBLISHED` is empty.

---

## v0.2.0

**Date:** 2026-11-11
**Previous release:** v0.1.0

### Added

- Container contract 2.1 (docs/CONTAINER_CONTRACT.md, section IEC 103): IEC 60870-5-103 over the FT 1.2 stream on one TCP connection, port 2401, unbalanced only, one-octet link address, the protection equipment as server and the control system as client. Client operations `connect`, `interrogate` (`--scn`), `clock-sync` (`--time`, `--broadcast`), `command` (`--fun`, `--inf`, `--dco`, `--rii`), `monitor`; confirmations with causes 8, 20 and 21; ASDU documents by function type and information number (`fun`, `inf`, `dpi`, `sin`, `time32`, `values`, `col`, `ascii`, `software`, `scn`, `dco`, `rii`, `data`); server events `interrogation`, `clock-sync`, `command`; `asduTypes` and the features `generalCommand`, `identification`, `measurands`, `broadcastClockSync`, `genericServices`, `disturbanceData` in capability documents. An image may be a client only.
- `fixtures/iec103/baseline` (an overcurrent protection device, function type 160: identification, nine indications, three measurands, three general commands of table 17, 160/16, 17 and 19, with the change of state after an executed command sent with cause 12 as clause 7.4.4 has it) with its own schema, `fixtures/schema/iec60870-5-103-fixture.schema.json`, and rules in `scripts/validate-fixtures.py`.
- IEC 103 images: `iec103-vitusdong` (vitusdong/iec103-dotnet v0.1.0, server and client), `iec103-ariec103` (masarray/ARIEC103 `ec08dd73`, client, on a TCP transport of its own since its serial port fails on a pty), `iec103-open103` (XVincentX/Open103 `887ff5a5`, client, compiled for Linux with a shim), `iec103-goiecp5` (riclolsen/go-iecp5 v0.4.7 cs103, client; built and tested, not published until its licence is settled).
- `scripts/smoke-iec103.sh`, `scripts/interop-iec103.sh`, `tests/iec103/cases.tsv` (9 cases; the commands use pairs of table 17 a client that follows the table sends, and collect the cause 12 report), `tests/iec103/known-bugs.tsv` (6 upstream defects with wire evidence; `ariec103-command-no-rii` and `open103-command-typical-fun` were seen against the server of go-iec60870-5's consumer suite), `make smoke-iec103`, `make interop-iec103`; `scripts/interop.sh` pairs every client with every server by their roles.
- The client result and capability schemas take the IEC 103 fields.

### Changed

- `make publish`, `publish-arch`, `publish-manifest` and `digests` leave out the images of `UNPUBLISHED` (`iec103-goiecp5`).
- `scripts/interop.sh`: when known bugs of both adapters of a pairing match an operation, the client's is counted (its request is the first frame of the exchange).

### Verified

Locally on linux/arm64 (Docker on macOS), 2026-11-11: smoke of the four IEC 103 images and the IEC 103 cross-stack run, counts in docs/COMPATIBILITY.md; the four IEC 103 images also build and answer for linux/amd64 under emulation. IEC 101 smoke unchanged.

---

## v0.1.0

**Date:** 2026-11-11
**Previous release:** none (successor of otfabric/iec104-interop v0.6.0 for the IEC 60870-5 family)

### Added

- Container contract 2.0 (docs/CONTAINER_CONTRACT.md): images `ghcr.io/otfabric/iec60870-5-interop-<standard>-<stack>`, entrypoint `/usr/local/bin/iec60870-5-interop`, readiness file `/run/iec60870-5-interop/ready`, `standard` in capability documents. IEC 104 is contract 1.3 under these names.
- IEC 60870-5-101 over a TCP byte stream (FT 1.2, IEC 60870-5-2 link procedures, no APCI), port 2401, one connection at a time; the link flags `--link-mode unbalanced|balanced`, `--link-address`, `--remote-link-address`, `--link-address-size`, `--cot-size`, `--ca-size`, `--ioa-size`, `--common-address`; the error `link-init-timeout`; C_TS_NA_1 (`fbp`).
- IEC 101 images `iec101-lib60870` (lib60870-C v2.4.1, CS101 master and slave on a pty bridged to TCP inside the driver) and `iec101-cbsigma` (cB-Sigma/iec60870 v0.3.0, package cs101 on the socket), both modes.
- `fixtures/iec101/baseline`, `tests/iec101/cases.tsv` (31 cases), smoke checks of the serial transport (`scripts/smoke-serial.sh`).
- The five IEC 104 adapters of iec104-interop v0.6.0 under `adapters/iec104/`, with their fixtures and case tables under `fixtures/iec104/` and `tests/iec104/`.
- Release workflow (native amd64/arm64 builds and self-tests, multi-arch GHCR images, `manifest.json` with digests), `make publish-arch`, `publish-manifest`, `digests`; Policy workflow.
- `scripts/smoke.sh` and `scripts/interop.sh` take the standard as their first argument and the link mode from `LINK_MODE`; results ids are `<standard>[.<link mode>].<case>`, implementations `<standard>-<stack>`.

### Verified

Locally on linux/arm64 (Docker on macOS), 2026-11-11; counts in docs/COMPATIBILITY.md.

---
