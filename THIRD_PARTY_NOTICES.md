# Third-party notices

The images published from this repository contain third-party software.
This file is copied into every image as `/licenses/THIRD_PARTY_NOTICES.md`,
next to the licence texts.

## What is licensed how

| Part | Licence |
|------|---------|
| Repository tooling, fixtures, schemas, scripts, documentation | MIT ([LICENSE](LICENSE)) |
| `adapters/iec104/lib60870/` (links lib60870-C) | GPL-3.0-or-later |
| `adapters/iec104/openmuc/` (links j60870) | GPL-3.0-or-later |
| `adapters/iec104/wendy512/` (links wendy512/iec104 and go-iecp5) | GPL-3.0-or-later |
| `adapters/iec104/cbsigma/` (links cB-Sigma/iec60870 and the modules it needs) | GPL-3.0-or-later |
| `adapters/iec104/part5/` (links pascaldekloe/part5) | GPL-3.0-or-later |
| `adapters/iec101/lib60870/` (links lib60870-C) | GPL-3.0-or-later |
| `adapters/iec101/cbsigma/` (links cB-Sigma/iec60870 and the modules it needs) | GPL-3.0-or-later |
| `adapters/iec101/digitalpetri/` (links digitalpetri/iec60870, EPL-2.0) | **EPL-2.0**, the one exception: see below |
| `adapters/iec103/common/dotnet/`, `adapters/iec103/vitusdong/`, `adapters/iec103/ariec103/` (link vitusdong/iec103-dotnet, ARIEC103) | GPL-3.0-or-later |
| `adapters/iec103/open103/` (compiles Open103's headers with its shim) | GPL-3.0-or-later |
| `adapters/iec103/goiecp5/` (links riclolsen/go-iecp5) | GPL-3.0-or-later |
| `adapters/iec102/gisce/` (imports gisce/iec870ree, AGPL-3.0) | GPL-3.0-or-later |
| `own/go-iec60870-5/` (links otfabric/go-iec60870-5, MIT; ADR-0012) | MIT |
| `codec/roboplc/` (a tool around roboplc/iec60870-5; docs/CODEC_CHECK.md) | MIT; the library it builds against is under the Bohemia Automation License, see below |
| The published reference images | GPL-3.0 (they contain the libraries below); `iec102-gisce` GPL-3.0-or-later and AGPL-3.0; `iec101-digitalpetri` EPL-2.0 |

The lib60870 and openmuc adapter programs are derivative works of GPL-3.0
libraries. The wendy512 adapter links an Apache-2.0 and an LGPL-3.0 library,
both of which may be combined into a GPL-3.0 work, and the cbsigma adapter
Apache-2.0, BSD-3-Clause and ISC libraries, which may be as well; the part5
adapter links a library dedicated to the public domain (CC0-1.0). All three are
under the same licence as the other two so that one licence covers
`adapters/`. All carry
`SPDX-License-Identifier: GPL-3.0-or-later`. Nothing in this repository is
linked into a consumer: a library that tests against the images talks to them
over TCP and reads their output, and is not affected by their licence.

## Codec check image `iec60870-5-interop-codec-roboplc` (not distributed)

`codec/roboplc/` builds against roboplc/iec60870-5 (commit
`ba53218f21b5bcd52e25c82748878490469698e0`, crate 0.2.1), unmodified, under
the Bohemia Automation License, which allows use for testing and education
and requires a purchased licence for modification, commercial or production
use. The image is built in CI for testing only and is never published,
released or otherwise distributed, so nothing of roboplc/iec60870-5 is
redistributed by this repository and no copy of its licence is kept in
`licenses/`; the image carries it in `/licenses`. Its Rust crates are pinned
by `codec/roboplc/Cargo.lock`.

## Image `iec60870-5-interop-iec104-lib60870`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| lib60870-C (MZ Automation GmbH) | v2.4.1, commit `7a388e3e133999e1ca77ba7521d55d074b7cd2bc` | GPL-3.0 | https://github.com/mz-automation/lib60870 |
| cJSON (Debian `libcjson1`) | Debian trixie | MIT | https://github.com/DaveGamble/cJSON |
| Mbed TLS, compiled into lib60870-C | 3.6.7, release tarball, SHA-256 `a7e8bcbec0e6f761b4af24f25677626b35f762f68eef79c08677a363212d11f6` | Apache-2.0 OR GPL-2.0-or-later; used under Apache-2.0, which may be combined into a GPL-3.0 work | https://github.com/Mbed-TLS/mbedtls |
| Adapter | this repository, `adapters/iec104/lib60870/` | GPL-3.0-or-later | https://github.com/otfabric/iec60870-5-interop |
| Base system | Debian trixie-slim | various; see `/usr/share/doc/*/copyright` in the image | https://www.debian.org |

Licence texts in the image: `/licenses/lib60870/COPYING` and
`/licenses/mbedtls/LICENSE`.

lib60870-C is also available from MZ Automation under a commercial licence.
This repository uses the GPL-3.0 release only.

## Image `iec60870-5-interop-iec104-openmuc`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| j60870 (Fraunhofer ISE, OpenMUC) | 1.8.0 | GPL-3.0 | https://www.openmuc.org/iec-60870-5-104/ ; sources on Maven Central: `org.openmuc:j60870:1.8.0:sources` |
| Gson (Google) | 2.14.0 | Apache-2.0 | https://github.com/google/gson |
| Adapter | this repository, `adapters/iec104/openmuc/` | GPL-3.0-or-later | https://github.com/otfabric/iec60870-5-interop |
| Eclipse Temurin JRE 25 and base system | Ubuntu noble | GPL-2.0 with Classpath Exception; various | https://adoptium.net |

Licence text in the image: `/licenses/j60870/COPYING`.

## Image `iec60870-5-interop-iec104-wendy512`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| wendy512/iec104 | v1.0.4, commit `8fb65c83865c94cf37a89d12c9c42dd8c1807cc4` | Apache-2.0 | https://github.com/wendy512/iec104 |
| wendy512/go-iecp5 (a descendant of thinkgos/go-iecp5) | v1.2.6, commit `2269ee79a5e137847bbdc811be71a1064d303560` | LGPL-3.0 | https://github.com/wendy512/go-iecp5 |
| Go standard library and runtime | 1.27.5 | BSD-3-Clause | https://go.dev |
| Adapter | this repository, `adapters/iec104/wendy512/` | GPL-3.0-or-later | https://github.com/otfabric/iec60870-5-interop |
| Base system | Debian trixie-slim | various; see `/usr/share/doc/*/copyright` in the image | https://www.debian.org |

Licence texts in the image: `/licenses/iec104/LICENSE`,
`/licenses/go-iecp5/LICENSE` and `/licenses/GPL-3.0.txt`.

go-iecp5 is linked statically into the adapter binary. The LGPL asks that a
recipient can relink the work against a modified library: the adapter's
source and build instructions are in this repository, and
`docker build -f adapters/iec104/wendy512/Dockerfile .` with another
`GOIECP5_VERSION`, or with a `replace` directive in `go.mod`, does that.

## Image `iec60870-5-interop-iec104-cbsigma`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| cB-Sigma/iec60870 | v0.3.0, commit `d0cad7ab6b8905d21dca12f4f7364e788c80ae17` | Apache-2.0 | https://github.com/cB-Sigma/iec60870 |
| cB-Sigma/iotsec | v0.1.0 | Apache-2.0 | https://github.com/cB-Sigma/iotsec |
| cB-Sigma/iotcrypto | v0.1.0 | Apache-2.0; its brainpool, ccm and bigmod packages BSD-3-Clause (see its `NOTICE`) | https://github.com/cB-Sigma/iotcrypto |
| cloudflare/circl | v1.6.3 | BSD-3-Clause | https://github.com/cloudflare/circl |
| decred secp256k1 (`github.com/decred/dcrd/dcrec/secp256k1/v4`) | v4.4.0 | ISC | https://github.com/decred/dcrd |
| golang.org/x/crypto | v0.57.0 | BSD-3-Clause | https://go.googlesource.com/crypto |
| Go standard library and runtime | 1.27.5 | BSD-3-Clause | https://go.dev |
| Adapter | this repository, `adapters/iec104/cbsigma/` | GPL-3.0-or-later | https://github.com/otfabric/iec60870-5-interop |
| Base system | Debian trixie-slim | various; see `/usr/share/doc/*/copyright` in the image | https://www.debian.org |

These are the modules linked into the adapter binary; `adapters/iec104/cbsigma/go.mod`
lists more, which the build does not link. The build copies the licence and
notice files of every linked module to `/licenses/<module path>/` (the
Apache-2.0 modules have a `NOTICE` as well) and fails when a module has
none; `/licenses/GPL-3.0.txt` is the adapter's.

## Image `iec60870-5-interop-iec104-part5`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| pascaldekloe/part5 | v0.3.0, commit `1aed6b914f5ce5fd070c0f37d57fc72fe7280a02` | CC0-1.0 (public domain dedication) | https://github.com/pascaldekloe/part5 |
| Go standard library and runtime | 1.27.5 | BSD-3-Clause | https://go.dev |
| Adapter | this repository, `adapters/iec104/part5/` | GPL-3.0-or-later | https://github.com/otfabric/iec60870-5-interop |
| Base system | Debian trixie-slim | various; see `/usr/share/doc/*/copyright` in the image | https://www.debian.org |

part5 has no dependencies. The build copies its `LICENSE` (the CC0 waiver) to
`/licenses/github.com/pascaldekloe/part5/` and fails when it has none;
`/licenses/GPL-3.0.txt` is the adapter's.

## Image `iec60870-5-interop-iec101-lib60870`

The same components as `iec60870-5-interop-iec104-lib60870` (lib60870-C
v2.4.1 at commit `7a388e3e133999e1ca77ba7521d55d074b7cd2bc`, GPL-3.0; Mbed
TLS 3.6.7, compiled into the library, Apache-2.0 OR GPL-2.0-or-later; cJSON
from Debian trixie, MIT), with the IEC 101 driver of this repository,
`adapters/iec101/lib60870/` (GPL-3.0-or-later). Licence texts in the image:
`/licenses/lib60870/COPYING`, `/licenses/mbedtls/LICENSE`.

## Image `iec60870-5-interop-iec101-cbsigma`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| cB-Sigma/iec60870 (package cs101) | v0.3.0, commit `d0cad7ab6b8905d21dca12f4f7364e788c80ae17` | Apache-2.0 | https://github.com/cB-Sigma/iec60870 |
| goburrow/serial | v0.1.0 | MIT | https://github.com/goburrow/serial |
| cB-Sigma/iotsec, cB-Sigma/iotcrypto, golang.org/x/crypto, cloudflare/circl, decred secp256k1 | as in `adapters/iec101/cbsigma/go.mod` | Apache-2.0, BSD-3-Clause, ISC | Go module proxy |
| Adapter | this repository, `adapters/iec101/cbsigma/` | GPL-3.0-or-later | https://github.com/otfabric/iec60870-5-interop |

The modules linked into the adapter binary are those `go list -deps` names
at build time; the Dockerfile copies the licence (and NOTICE) file of every
one of them to `/licenses/<module path>/` and fails when one has none.

## Image `iec60870-5-interop-iec101-digitalpetri`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| digitalpetri/iec60870 (modules iec60870-core, -cs101, -cs104, -application, -transport-tcp, -tcp) | commit `a94e5c8fdd3623ccb6aab974e0a2f5c5c36dfafa` (0.1.0-SNAPSHOT, no release) | EPL-2.0 | https://github.com/digitalpetri/iec60870 |
| Netty (buffer, codec, common, handler, resolver, transport, transport-native-unix-common) | 4.1.142.Final | Apache-2.0 | https://netty.io (Maven Central) |
| SLF4J API and simple binding | 2.0.20 | MIT | https://www.slf4j.org (Maven Central) |
| JSpecify | 1.0.1 | Apache-2.0 | https://jspecify.dev (Maven Central) |
| jOOU | 0.9.6 | Apache-2.0 | https://github.com/jOOQ/jOOU (Maven Central) |
| Gson (Google), with Error Prone annotations | 2.14.0, 2.48.0 | Apache-2.0 | https://github.com/google/gson (Maven Central) |
| Adapter | this repository, `adapters/iec101/digitalpetri/` | EPL-2.0 | https://github.com/otfabric/iec60870-5-interop |
| Eclipse Temurin JRE 25 and base system | Ubuntu noble | GPL-2.0 with Classpath Exception; various | https://adoptium.net |

digitalpetri/iec60870 is EPL-2.0 and names no Secondary License (EPL-2.0
Exhibit A), so it may not be combined with GPL code into one program. Unlike
every other adapter, this one is therefore distributed under EPL-2.0, the
library's own licence; the libraries it links besides are permissive.
Nothing GPL is in this image. The library is not on Maven Central: the
Dockerfile builds it from the pinned commit, which with the Dockerfile is the
corresponding source. Licence texts in the image: `/licenses/EPL-2.0.txt`,
`/licenses/digitalpetri-iec60870/LICENSE.md`, `/licenses/Apache-2.0.txt`, and
the licence files the other jars carry, under `/licenses/<jar>/`
(`/licenses/JARS.txt` lists every jar in the adapter).

## Image `iec60870-5-interop-iec103-vitusdong`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| vitusdong/iec103-dotnet (Iec103) | v0.1.0, commit `38aa54ce52b0451fd073d9865c5a5ea52f975018` | MIT | https://github.com/vitusdong/iec103-dotnet |
| System.IO.Ports, System.Text.Encoding.CodePages and their runtime packages (NuGet) | 8.0.0, content hashes in `adapters/iec103/vitusdong/packages.lock.json` | MIT | https://github.com/dotnet/runtime |
| .NET 8 runtime and base system | `mcr.microsoft.com/dotnet/runtime:8.0-bookworm-slim`, by digest | MIT; various (Debian bookworm) | https://github.com/dotnet/dotnet-docker |
| Adapter | this repository, `adapters/iec103/vitusdong/`, `adapters/iec103/common/dotnet/` | GPL-3.0-or-later | https://github.com/otfabric/iec60870-5-interop |

Licence texts in the image: `/licenses/vitusdong-iec103-dotnet/` (LICENSE and
NOTICE; the NOTICE names the copy of ArIEC103 in the library's tests, which is
not in the image), `/licenses/nuget/<package>/<version>/` and
`/licenses/dotnet-runtime-*`. Microsoft.SourceLink is a build tool of the
library and not in the image; its `.nuspec` with the licence expression (MIT)
is kept with the others.

## Image `iec60870-5-interop-iec103-ariec103`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| masarray/ARIEC103 (ArIEC103.Core, ArIEC103.Master) | commit `41c42800edf77515ae8dbd83750185e50dfee42f` (v1.2.31-5, Directory.Build.props 1.3.0) | Apache-2.0 | https://github.com/masarray/ARIEC103 |
| System.IO.Ports and its runtime packages (NuGet) | 8.0.0, content hashes in `adapters/iec103/ariec103/packages.lock.json` | MIT | https://github.com/dotnet/runtime |
| .NET 8 runtime and base system | `mcr.microsoft.com/dotnet/runtime:8.0-bookworm-slim`, by digest | MIT; various (Debian bookworm) | https://github.com/dotnet/dotnet-docker |
| Adapter | this repository, `adapters/iec103/ariec103/`, `adapters/iec103/common/dotnet/` | GPL-3.0-or-later | https://github.com/otfabric/iec60870-5-interop |

Licence texts in the image: `/licenses/masarray-ARIEC103/` (LICENSE, NOTICE,
THIRD_PARTY_NOTICES.md), `/licenses/nuget/` and `/licenses/dotnet-runtime-*`.

## Image `iec60870-5-interop-iec103-open103`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| XVincentX/Open103 (Open103 headers, compiled into `libopen103.so`) | commit `887ff5a5d909e9a23f94dafa2a5c4bdbb20f30ee` | Apache-2.0 | https://github.com/XVincentX/Open103 |
| .NET 8 runtime and base system | `mcr.microsoft.com/dotnet/runtime:8.0-bookworm-slim`, by digest | MIT; various (Debian bookworm, including libstdc++) | https://github.com/dotnet/dotnet-docker |
| Adapter and Linux shim | this repository, `adapters/iec103/open103/`, `adapters/iec103/common/dotnet/` | GPL-3.0-or-later | https://github.com/otfabric/iec60870-5-interop |

Licence texts in the image: `/licenses/XVincentX-Open103/LICENSE` and
`/licenses/dotnet-runtime-*`.

## Image `iec60870-5-interop-iec103-goiecp5`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| riclolsen/go-iecp5 (packages cs103, cs101, asdu, clog, secevent) | v0.7.1, commit `2e6535e14a8e646f9599296ba219c5d0305fbda8` | LGPL-3.0 by its LICENSE file; its README and the cs103 file headers say GPL-3.0 | https://github.com/riclolsen/go-iecp5 |
| go.bug.st/serial, creack/goselect, golang.org/x/sys | as in `adapters/iec103/goiecp5/go.mod` | BSD-3-Clause | Go module proxy |
| Adapter | this repository, `adapters/iec103/goiecp5/` | GPL-3.0-or-later | https://github.com/otfabric/iec60870-5-interop |

Either reading of go-iecp5's licence allows it in a GPL-3.0-or-later work; the
image is still not published until the maintainer has settled which one
applies (versions.yaml). The licence files of the linked modules are copied as
for the other Go adapters; `/licenses/GPL-3.0.txt` has the GPL text.

## Image `iec60870-5-interop-iec102-gisce`

| Component | Version | Licence | Source |
|-----------|---------|---------|--------|
| gisce/iec870ree (package `iec870ree`, Python source, unmodified, in `/opt/iec870ree`) | v0.14.1, commit `993242daa3e998c9d86948881d97835438d8bef3` | AGPL-3.0 | https://github.com/gisce/iec870ree |
| bitstring | 3.1.5 | MIT | PyPI |
| six | 1.17.0 | MIT | PyPI |
| pytz | 2026.6 | MIT | PyPI |
| python-dateutil | 4.0.0 | Apache-2.0 AND BSD-3-Clause | PyPI |
| Python (the base image `python:3.12-slim-bookworm`, pinned by digest) | 3.12 | PSF-2.0 | https://www.python.org |
| Adapter | this repository, `adapters/iec102/gisce/` | GPL-3.0-or-later | https://github.com/otfabric/iec60870-5-interop |

The adapter imports the library; the library stays under the AGPL-3.0, which
section 13 of the GPL-3.0 allows to be combined with a GPL-3.0 work. The image
contains the complete source of both (Python is shipped as source), and the
public Dockerfile, the pinned commit and `adapter.py` are the corresponding
source; AGPL-3.0 section 13 asks for the source to be offered to users who
interact with the program over a network, which this does (the image is a
client and serves nobody). Licence texts in the image:
`/licenses/gisce-iec870ree/LICENSE` (AGPL-3.0, copied from the pinned commit),
`/licenses/pypi/<package>/` (the licence files of the PyPI packages),
`/licenses/python-LICENSE.txt`, `/licenses/GPL-3.0.txt`. setuptools 84.2.1
(MIT) builds bitstring and is not in the image.

The scripted meter of the IEC 102 smoke test (`tests/iec102/meter.py`, MIT)
runs in the same pinned Python image; it is not part of any published image.

## Images `iec60870-5-interop-<standard>-otfabric`

OT Fabric's own stack, otfabric/go-iec60870-5 (MIT, Go, standard library
only), behind the contract: `own/go-iec60870-5/`, MIT. Built with the Go
toolchain (BSD-3-Clause); every linked module's licence is in the image under
`/licenses/<module>/`, the list in `/licenses/BUNDLED-MODULES.txt`. Not a
reference image and not in a release of this repository
(own/go-iec60870-5/README.md).

## Corresponding source

For every published image the complete corresponding source is:

1. this repository at the release tag named by the image's
   `org.opencontainers.image.version` label and by `print-capabilities`
   (`adapterVersion`), which contains the adapter source and the build
   instructions (the Dockerfile); and
2. the upstream sources at exactly the versions pinned by that Dockerfile,
   `adapters/iec104/openmuc/pom.xml`, the `go.mod` of `adapters/iec104/wendy512`, `adapters/iec104/cbsigma`,
   `adapters/iec104/part5`, `adapters/iec101/cbsigma` and `adapters/iec103/goiecp5`, the
   `packages.lock.json` of the .NET adapters of `adapters/iec103/`, the
   `requirements.txt` (versions and hashes) of `adapters/iec102/gisce`, recorded in [versions.yaml](versions.yaml) and
   in the `manifest.json` of the release.

`docker build -f adapters/<standard>/<adapter>/Dockerfile .` at the release tag
reproduces the image from those sources.

Each GitHub release of this repository records the upstream revisions and
image digests it was built from.
