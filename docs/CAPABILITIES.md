# Capabilities

`print-capabilities` tells a consumer what an adapter image can do, so that a
test suite can skip what a stack does not support instead of failing on it.

A capability is declared `true` only when the self-tests of this repository
exercise it for that adapter. An upstream library having an API for something
is not enough.

## Document

One JSON object on one line ([schema](../schemas/capabilities.schema.json)):

```json
{
  "schemaVersion": "1.0",
  "adapter": "lib60870",
  "adapterVersion": "v0.1.0",
  "protocol": "iec60870-5-104",
  "standard": "iec60870-5-104",
  "upstream": {
    "name": "lib60870-C",
    "version": "v2.4.1",
    "revision": "7a388e3e133999e1ca77ba7521d55d074b7cd2bc",
    "license": "GPL-3.0",
    "language": "C",
    "independentEngine": true
  },
  "roles": { "server": true, "client": true },
  "features": { "generalInterrogation": true, "...": false },
  "pointTypes": ["M_SP_NA_1", "..."],
  "commandTypes": ["C_SC_NA_1", "..."],
  "clientOperations": ["connect", "..."]
}
```

| Field | Meaning |
|-------|---------|
| `adapter` | Stack name; the image is `iec60870-5-interop-<standard>-<adapter>` |
| `protocol`, `standard` | The standard: `iec60870-5-101`, `-102`, `-103` or `-104` (`protocol` is the name of contract 1.x and has the same value) |
| `transport`, `linkModes` | IEC 101/102/103 only: `tcp-stream`, and the link modes the self-tests exercise |
| `adapterVersion` | Release of this repository the image was built from (`dev` for a local build) |
| `upstream` | The implementation inside: name, exact version and revision, licence, language |
| `upstream.engine` | Optional: the protocol engine (`name`, `version`, `license`) when the upstream is a layer over another project, as wendy512/iec104 is over go-iecp5 |
| `upstream.independentEngine` | `false` when the adapter wraps the protocol engine of another adapter, or is OT Fabric's own stack (`own/`). Results from such an adapter do not count as an additional independent implementation |
| `roles` | Which of `server` and `client` the image provides |
| `features` | See below; every value is a boolean |
| `pointTypes` | Point types a fixture may use with this adapter |
| `commandTypes` | Command types a fixture may use; the CP56Time2a variant of each is accepted too when `timeTaggedCommands` is true |
| `clientOperations` | Operations of `client` |
| `asduTypes` | IEC 102 and 103: the type identifications the image decodes (`monitor`) and sends (`control`) |
| `linkAddressSizes`, `caSizes`, `profiles` | IEC 102: the link address and common address sizes and the profiles (`standard`, `ree`) the image supports ([contract](CONTAINER_CONTRACT.md#iec-102-capabilities)) |
| `linkAddressSizes`, `cotSizes`, `caSizes`, `ioaSizes` | IEC 101 (contract 2.3): the field sizes the image takes; another is a usage error ([contract](CONTAINER_CONTRACT.md#field-sizes)) |

## Features of the IEC 104 images

| Feature | Meaning | lib60870 | openmuc | wendy512 | cbsigma | part5 |
|---------|---------|:--------:|:-------:|:--------:|:-------:|:-----:|
| `generalInterrogation` | Station interrogation (QOI 20), both roles | yes | yes | yes | yes | yes |
| `groupInterrogation` | Interrogation groups 1..16 (QOI 21..36): a station answers the groups of its fixture and refuses the others | yes | yes | yes | yes | yes |
| `counterInterrogation` | General counter request, read | yes | yes | yes | yes | yes |
| `read` | Read command, including the refusal of an unknown address | yes | yes | yes | yes | yes |
| `clockSync` | Clock synchronization command | yes | yes | yes | yes | yes |
| `testCommand` | Test command with time tag (C_TS_TA_1) | yes | yes | yes | yes | yes |
| `directCommands` | Execute without select | yes | yes | yes | yes | yes |
| `selectBeforeOperate` | Select, execute, and `selectRequired` objects | yes | yes | yes | yes | yes |
| `commandDeactivation` | Cancelling a selection (cause 8) | yes | yes | yes | yes | yes |
| `timeTaggedCommands` | The CP56Time2a command types, as station and as controlling station | yes | yes | no ² | yes | yes ¹⁰ |
| `spontaneousOnCommand` | The time-tagged report after an executed command | yes | yes | yes | yes | yes |
| `apciParameters` | The `--k --w --t0..--t3` flags | yes | yes ¹ | yes ¹ | yes ¹ | yes ¹ |
| `multipleConnections` | Independent simultaneous sessions | yes | yes | yes | yes | yes |
| `pointQualityOnBitstring` | A quality descriptor other than good on `M_BO_NA_1` | yes | yes | yes | yes | yes |
| `tls` | IEC 62351-3 transport security in both roles: `tlsServer` and `tlsClient` | yes | yes | no ³ | yes | no ¹¹ |
| `tlsServer` | The [TLS flags](CONTAINER_CONTRACT.md#transport-security-flags) on `server` | yes | yes | no ³ | yes | no ¹¹ |
| `tlsClient` | The TLS flags on `client` | yes | yes | yes | yes | no ¹¹ |
| `dataTransferEvents` | The server events `data-transfer-started` and `data-transfer-stopped` | yes | yes | no ⁴ | yes ⁵ | yes ¹² |
| `fileTransfer` | The file transfer types 120..125 in ASDU documents | yes | yes | no ⁶ | yes | no ¹³ |
| `fileServer` | The station serves the `files` of a fixture | yes | yes ⁷ | yes ⁷ | yes | no ¹³ |
| `fileClient` | The `file-get` operation | yes | yes ⁷ | no ⁶ | yes | no ¹³ |
| `fileUploadServer` | The station takes the `uploads` of a fixture | yes | yes ⁷ | no ⁶ | yes | no ¹³ |
| `fileUploadClient` | The `file-put` operation | yes | yes ⁷ | yes ⁷ | yes | no ¹³ |
| `fileDirectoryServer` | The station answers a directory call with F_DR_TA_1 | yes | yes ⁷ | yes ⁷ | yes | no ¹³ |
| `fileDirectoryClient` | The `file-dir` operation | yes | yes ⁷ | yes ⁷ | yes | no ¹³ |
| `redundancyServer` | `server --redundancy-group`: one group of connections, one started | yes | yes | no ⁸ | yes | no ¹⁴ |
| `redundancyClient` | The `redundancy` operation | yes | yes | yes | yes | no ¹⁴ |
| `secureAuthentication` | The [security flags](CONTAINER_CONTRACT.md#security-flags): the A-Profile of IEC 62351-5, as station and as controlling station | no | no | no | yes ⁹ | no |

¹ j60870 cannot switch the idle test off and requires `t3 >= t1`; go-iecp5
requires every timer between 1 and 255 seconds; cB-Sigma/iec60870 takes a
timer of 0 for its default, so it cannot switch the idle test off either, and
neither can pascaldekloe/part5, which also takes 0 for its default
(`session/config.go`) and panics on t0, t1 or t2 beyond 255 seconds.
`--t3 0` is a usage error for these four adapters.

² go-iecp5 v1.2.6 encodes C_SC_TA_1 .. C_SE_TC_1 but has no length for them, so it
drops them on reception: a station never sees the command and a controlling
station never sees its confirmation.

³ go-iecp5 v1.2.6 has no station over TLS. `cs104/server.go:71` calls
`net.Listen("tcp", ...)`; the `TLSConfig` field (`server.go:28`) is never read.
`SrvSession` has unexported fields and an unexported `run`
(`server_session.go:27-58`, `:157`), so an adapter cannot hand it a TLS
connection, and `NewServerSpecial` dials out instead of listening
(`server_special.go:100`). wendy512/iec104 v1.0.4 (`server/core.go`) adds nothing.
Its client does TLS (`ClientOption.SetTLSConfig`), so `tlsClient` is true.

⁴ go-iecp5 v1.2.6 answers STARTDT and STOPDT without telling the application
(`cs104/server_session.go:303-311`).

⁵ cB-Sigma/iec60870 tells the application when STARTDT is confirmed, but
not when STOPDT is: the adapter watches the state of the link and emits
`data-transfer-stopped` when it changes.

⁶ go-iecp5 v1.2.6 cannot receive F_SG_NA_1: `asdu/identifier.go:167-233` has no
entry for it, `fixInfoObjSize` in `asdu/asdu.go` fails in `UnmarshalBinary`, and
the ASDU is dropped (`cs104/client.go:433`, `cs104/server_session.go:341`). So
a controlling station cannot download and a station cannot take an upload.
What it needs to receive for the other direction it can, which is why those
are true.

⁷ The upstream has the information elements but no procedure: j60870 1.8.0 and
go-iecp5 v1.2.6 leave it to the application, so the adapter runs it
(`FileStation.java`, `files.go`). j60870's own `sendDirectory` cannot be used:
it sends cause 13 (`Connection.java:1541`) and writes the elements of
`ASdu.java:533-543`, so the adapter builds the F_DR_TA_1 itself.

⁸ go-iecp5 v1.2.6 keeps the started state in a local variable of `run()`
(`cs104/server_session.go:170`, `:305`, `:311`) with no callback and queues in
`Send()` regardless (`:531`), so a group of connections cannot follow which is
started. The client only needs STARTDT and STOPDT on two connections, so
`redundancyClient` is true.

⁹ The adapter is the only one with the A-Profile, so the secure cases of the
self-tests run cB-Sigma against itself; their value is for consumers that
pair it with another implementation. The flags give a station one
certificate and one set of trusted authorities and pins, so the association
is authenticated with certificates only.

¹⁰ pascaldekloe/part5 v0.3.0 is a toolkit: it has a session engine for either
side of a connection (`session.TCP`), the information element types and a
decoder of the monitor direction (`MonitorDataUnit`), but no station
application and no decoder of the control direction. The adapter's station
answers the fixture itself and reads every command, with or without time tag,
with part5's element types (`info.CmdQual`, `info.SetPtQual`, `info.Norm`,
`info.CP56Time2a`); the controlling station builds its commands with part5's
`Command` builders and adds the time tag. The APCI, the ASDU header and the
elements on the wire are part5's in both roles.

¹¹ part5 v0.3.0 has no TLS. `session.TCP` takes any `net.Conn`, so the adapter
could hand it a `crypto/tls` connection, but that would test Go's TLS, not
part5.

¹² part5 reports every level of a session on `Station.Level`: Down when it
opens, Up on STARTDT, Down on STOPDT. It reports Down as well when a started
session closes; the adapter emits `data-transfer-stopped` only when the
session is still open after it.

¹³ part5 v0.3.0 has the type identifications of file transfer
(`info.F_FR_NA_1` ...) but no information elements or procedure for them.

¹⁴ part5 v0.3.0 has no notion of a redundancy group, and its client side is
one session per connection with no hook to run two.

OT Fabric's own image `iec104-otfabric` (`own/go-iec60870-5`, not a reference)
declares every feature in this table.

A capability is a property of the adapter and of the upstream version in the
image. The self-tests read it from the image and skip what a pairing lacks
(the `needs` column of [tests/iec104/cases.tsv](../tests/iec104/cases.tsv), [tests/iec101/cases.tsv](../tests/iec101/cases.tsv) and
[tests/iec104/feature-cases.tsv](../tests/iec104/feature-cases.tsv)), so "no" here
means "not tested", never "tested and failing".

## Features of the IEC 101 images

| Feature | Meaning | lib60870 | cbsigma | digitalpetri |
|---------|---------|:--------:|:-------:|:------------:|
| `unbalancedMode` | Unbalanced transmission: the client polls (class 2, class 1 on ACD) | yes | yes | yes |
| `balancedMode` | Balanced transmission: both stations are primaries | yes | yes | yes |
| `distinctBalancedAddresses` | Balanced, `--remote-link-address` other than `--link-address` | yes | no (cB-Sigma uses the controlled station's address in both directions; another value is a usage error) | no (digitalpetri puts the station's own address in every frame it sends and ignores the address of what it receives; another value is a usage error) |
| `unbalancedCommonAddress` | Contract 2.3. Unbalanced client: a request may carry a common address other than `--link-address` | yes | yes | no (its master sends an ASDU to the station whose link address equals the common address, and one with the broadcast common address as SEND/NO REPLY to all stations; such a request is a usage error) |
| `generalInterrogation`, `groupInterrogation`, `counterInterrogation`, `read`, `clockSync` | As for IEC 104 | yes | yes | yes |
| `testCommand` | Test command C_TS_NA_1 (IEC 101 has no C_TS_TA_1) | yes | yes | yes |
| `directCommands`, `selectBeforeOperate`, `commandDeactivation`, `spontaneousOnCommand` | As for IEC 104 | yes | yes | yes |
| `pointQualityOnBitstring` | As for IEC 104 (the baseline fixture has no flag on M_BO_NA_1; not exercised for IEC 101 yet) | yes | yes | yes |
| `timeTaggedCommands` | IEC 101 has no CP56Time2a command types | no | no | no |
| `apciParameters`, `multipleConnections`, `dataTransferEvents`, `tls`, `tlsServer`, `tlsClient`, `file*`, `redundancy*`, `secureAuthentication` | IEC 104 only | no | no | no |

Field sizes (contract 2.3), the same for all three images, each read from
the library's source: `linkAddressSizes` `[0, 1, 2]` (0 in balanced mode
only), `cotSizes` `[1, 2]`, `caSizes` `[1, 2]`, `ioaSizes` `[1, 2, 3]`.
lib60870-C: `LinkLayerParameters.addressLength` and
`CS101_AppLayerParameters` `sizeOfCOT`, `sizeOfCA`, `sizeOfIOA`; cB-Sigma:
`cs101` `AddrSize` and `iec.Params`; digitalpetri: `LinkSettings.linkAddressLength`
and `ProtocolProfile`. The cross-stack run exercises 2/2/2/3, 1/2/1/3,
2/1/2/2 and 0/1/1/2 (balanced) in the order link address, cause, common
address, object address; a one-octet object address needs another fixture.

The digitalpetri station answers every request of the fixture in the
library's raw-ASDU hook (`ServerHandler.onRawAsdu`): the library's own
station model sends one object per interrogation ASDU, reports with cause 11
only and refuses a deactivation with cause 45, none of which is the fixture's
behaviour (FIXTURES.md). The FT 1.2 link, the ASDU codec and the TCP transport
are the library's.

`pointTypes`: M_SP_NA_1, M_DP_NA_1, M_ST_NA_1, M_BO_NA_1, M_ME_NA_1,
M_ME_NB_1, M_ME_NC_1, M_IT_NA_1. `commandTypes`: C_SC_NA_1, C_DC_NA_1,
C_RC_NA_1, C_SE_NA_1, C_SE_NB_1, C_SE_NC_1. `clientOperations`: connect,
interrogate, counter-interrogate, read, clock-sync, test-command, command,
monitor.

Observed, not a feature: a balanced lib60870 station (and station A)
accepts frames carrying any link address; cB-Sigma's station ignores frames
for another address. Both are permitted readings of a point-to-point
balanced line; the smoke test therefore makes a link start-up fail with a
link address field of another size, not with another address.

## Features of the IEC 102 images

One reference image, a client (controlling station) only: there is no open IEC
102 controlled station ([REFERENCE_STACKS.md](REFERENCE_STACKS.md)). OT
Fabric's own image `iec102-otfabric` (not a reference, [below](#ot-fabrics-own-images))
has a station, and gisce's results against it are the only cross-stack IEC 102
runs here.

| Item | gisce |
|------|:-----:|
| `roles` | client |
| `linkModes` | unbalanced |
| `linkAddressSizes`, `caSizes` | `[2]`, `[2]` ¹ |
| `profiles` | standard, ree |
| `clientOperations` | connect, read-totals, read-time, set-time, read-product, read-tariff |
| `integratedTotals` (C_CI_NT_2, C_CI_NU_2) | yes ² |
| `readTime` (C_TI_NA_2), `productIdentification` (C_RD_NA_2) | yes |
| `setTime`, `clockSync` (C_CS_TA_2) | yes ³ |
| `tariffInformation` (C_TA_VC_2, C_TA_VM_2) | yes ⁴ |
| `reeSession` (C_AC_NA_2, C_FS_NA_2) | yes ⁵ |
| `asduTypes.monitor` (decoded) | 8, 11, 71, 72, 135, 136 |
| `asduTypes.control` (sent) | 100, 103, 122, 123, 133, 134, 181, 183, 187 |

1. gisce/iec870ree packs the link address and the measuring point address as
   two octets (`struct "H"`) and parses received frames the same way; other
   sizes are usage errors.
2. The library's `read_absolute_values` / `read_incremental_values` take a
   register name (11, 12, 21) and always ask for addresses 1..8; the adapter
   runs the same five calls with `--record`, `--first` and `--last` set on
   the library's request object. It decodes M_IT_TG_2 and M_IT_TK_2 only
   (4-octet totals without a signature octet, one common time a).
3. The library writes the SU bit of the time b from the rules of
   Europe/Madrid, whatever the time zone of the container; it sets the time
   it is given (the adapter passes `--time` to `C_CS_TA_2`, the library's own
   `set_datetime` sends the current time).
4. `M_TA_VX_2` decodes the first 63-octet record of an ASDU only: a station
   must send one record per ASDU (as the fixture behaviour does). The times
   of a record reach the adapter as the library's datetimes, so their SU bit
   is not reported.
5. `authenticate` returns whatever frame came first and the library does not
   look at the P/N bit; the adapter reads the confirmation from the recorded
   frames, so a refused key is `login-refused`. The library cannot parse the
   single character E5h (it raises on that start octet): a station must
   answer with fixed frames.

## Features of the IEC 103 images

All four are `linkModes` `["unbalanced"]`, `transport` `tcp-stream`, with
`pointTypes` and `commandTypes` empty and `clientOperations` connect,
interrogate, clock-sync, command, monitor, and (contract 2.3) the operations
of the generic services and the disturbance data the table gives them. The
IEC 101/104 features not in the table are false.

| Feature | Meaning | vitusdong | goiecp5 | ariec103 | open103 |
|---------|---------|:---------:|:-------:|:--------:|:-------:|
| `roles` | | server, client | client | client | client |
| `generalInterrogation` | ASDU 7 / 8 | yes | yes | yes | yes |
| `clockSync` | ASDU 6, addressed | yes | yes | yes ¹ | yes ² |
| `unbalancedCommonAddress` | Client (contract 2.4): a request may carry a common address other than `--link-address`, such as the global address 255 | yes | yes | yes | no (IEC8705103Manager is made with one address, which its requests carry as the common address) |
| `directCommands`, `generalCommand` | ASDU 20 and its confirmation | yes ³ | yes | yes ⁴ | yes ⁵ |
| `identification` | ASDU 5 after the reset of the communication unit | yes ⁶ | yes | yes | yes |
| `measurands` | Server: the fixture's measurands as class 2 data. Client: ASDU 3 and 9 | no ⁷ | yes | yes | yes |
| `broadcastClockSync` | `clock-sync --broadcast` (SEND/NO REPLY to 255) | no | no | no | no |
| `genericServices` | Client: `generic-read`, `generic-write`. Server: the fixture's generic entries | yes ⁸ | no ¹⁰ | no ¹¹ | no ¹² |
| `disturbanceList` | Client: `disturbance-list`. Server: the fixture's ASDU 23 | yes ⁹ | no ¹⁰ | no ¹¹ | no ¹² |
| `disturbanceData` | Client: `disturbance-transfer` | yes ⁹ | no ¹⁰ | no ¹¹ | yes ¹² |
| `disturbanceDataServer` | Server: the fixture's records with tags and values | no ⁹ | - | - | - |
| `asduTypes.monitor` (decoded) | | 1, 5, 6, 8, 10, 23, 26, 27, 29..31 | 1..6, 8, 9 | 1, 2, 5..9, 20, 23 | 1, 2, 4, 5, 9, 23, 26..31 |
| `asduTypes.control` (sent) | | 6, 7, 10, 20, 21, 24, 25 | 6, 7, 20 | 6, 7, 20 | 6, 7, 20, 24, 25 |

Every client decodes the ASDU documents itself from the octets its library
hands it (contract: the standard's layout, `data` otherwise); `asduTypes`
says what the library knows.

1. ArIEC103 sends ASDU 6 with a CP32Time2a and one zero octet instead of a
   CP56Time2a (`tests/iec103/known-bugs.tsv`).
2. Open103's `TimeSync` takes a `time_t`: the milliseconds of `--time` are lost.
3. Iec103Server confirms with ASDU 1 cause 11 (known bug) and sends no
   change of state with cause 12 after it (clause 7.4.4): its `Cot103` has
   remote operation as 11, and the session queue that would take another
   ASDU is private, so the adapter cannot add the report the fixture
   specifies. It executes a command for any indication of the station, not
   only the fixture's `commands` (it has no notion of a command list), so
   160/18, an indication without a command, is not refused.
4. ArIEC103's general command has no return information identifier: `--rii`
   is accepted and not sent (known bug `ariec103-command-no-rii`).
5. Open103 sends a command only when its INF fits the function type of the
   station's identification (16..19 for 160, any for 128, none for 255, with
   a fall-through in its switch); otherwise the result is the error `failed`
   (known bug `open103-command-typical-fun`).
6. Two ASDU 5 (INF 80 cause 4, INF 81 cause 5) of eight characters, without
   COL and software identification (known bug).
7. Iec103Server sends one raw 16-bit value per ASDU 9 only, so the adapter
   gives it none of the fixture's measurands; class 2 has no data. The
   feature is one per image, so it is false for the vitusdong client too,
   although its documents decode ASDU 3 and 9 like the others.
8. vitusdong/iec103-dotnet `Iec103Client.ReadGenericEntries` and
   `WriteGenericValue` (src/Iec103/Iec103Client.cs:288-313), and
   `Iec103Server.HandleGenericRead` / `HandleGenericWrite`
   (src/Iec103/Iec103Server.cs:538-645), serving `GenericEntries`. Both sides
   use INF 0 for every generic ASDU (src/Iec103/Asdu103.cs:409, 429) instead
   of the information numbers of table 18; the server's write acknowledgement
   carries a reply code (Asdu103.cs:495). Known bugs
   `vitusdong-generic-command-inf`, `vitusdong-generic-answer-inf`
   (`tests/iec103/known-bugs-consumer.tsv`).
9. Client: `RequestDisturbanceList`, `ReadDisturbance` and
   `ReadDisturbanceTags` (src/Iec103/Iec103Client.cs:354-528); the adapter
   runs `ReadDisturbance` and then `ReadDisturbanceTags`, which reports no tag
   positions (`pos` null), and neither reports TOV or NOF. Its procedure is
   not that of clause 7.4.7 (known bug `vitusdong-disturbance-procedure`),
   and it reads SOF from the wrong bits (`vitusdong-sof-bits`). Server:
   `HandleDisturbanceCommand` (src/Iec103/Iec103Server.cs:647-757) answers
   TOO 24 with the fixture's records (ASDU 23: `vitusdong-disturbance-list-asdu23`)
   and the selection with their ASDU 26 and 27, but it generates the values
   of a channel (`DisturbanceChannel103Model.GenerateSamples`, a sine) and
   sends the first eight indications of the station as tags, so it cannot
   serve the fixture's records: `disturbanceDataServer` false. It also sends
   no ASDU 28, offers every channel at once, 100 values per ASDU 30 with
   NFE from 1, and no ASDU 23 after an interrogation (read in the source and
   seen against its own client; no pairing evaluates it).
10. riclolsen/go-iecp5 cs103 names the type identifications 10, 11, 21 and
    23..31 (v0.7.1, cs103/asdu.go:49-65, "Disturbance data transfer (not implemented
    by this package)") and has no builder or decoder for any of them
    (cs103/elements.go:436-462 and monitor.go build other types only).
11. ARIEC103 builds ASDU 6, 7 and 20 only
    (src/ArIEC103.Master/Protocol/Iec103AsduBuilder.cs:8-35), its
    `AsduDecoder` names type 23 ("Disturbance-related ASDU") and decodes none
    of 10, 11, 23..31 (src/ArIEC103.Core/Parsing/AsduDecoder.cs:116-117, 174), and its
    slave simulator answers every other variable ASDU with a bare ACK
    (src/ArIEC103.Master/Slave/Iec103SlaveSimulatorSession.cs:260-263).
12. Open103: `GenericService()` returns false ("Siprotec cannot handle
    this", Open103/IEC8705103Manager.h:523); the disturbance data are
    `DisturbanceData` and its handlers (IEC8705103Manager.h:485-514,
    759-1047), the control system's side of figure 10, started by the ASDU 23
    the station sends: it selects the first fault of the list, so there is no
    `disturbance-list` and no `--fun` (its orders carry the identified
    function type). `DisturbanceData` flows off its end without a return for
    the types 23 to 30, which GCC compiles as unreachable; the shim calls the
    handlers as `DisturbanceData` dispatches them. It reads NFE of ASDU 30
    from the wrong octets (known bug `open103-asdu30-nfe`) and keeps no TOV
    or NOF (null in results).

The server of vitusdong also has no general-interrogation flag: an indication
with `gi: false` is left out of its station model. It finds the station by the
link address and does not check the common address of an ASDU, so
`--common-address` of the server must equal `--link-address` (a usage error
otherwise).

## OT Fabric's own images

`iec101-otfabric`, `iec102-otfabric`, `iec103-otfabric` and `iec104-otfabric`
are go-iec60870-5 behind the contract (`own/go-iec60870-5`, ADR-0012), with
`upstream.independentEngine: false`. They are not references: not in a
release or `manifest.json`, and their results never count as an independent
implementation. Each has both roles. What each declares is the standard's
full set of this contract, apart from the features of other standards:

| Image | Declares |
|-------|----------|
| `iec101-otfabric` | unbalanced and balanced; every field size (link address 0, 1, 2; cause 1, 2; common address 1, 2; object address 1, 2, 3); `unbalancedCommonAddress`, `distinctBalancedAddresses`; the 8 point types, 6 command types and 8 operations |
| `iec102-otfabric` | link address and common address of 1 or 2 octets; profiles standard and ree; every IEC 102 feature and operation |
| `iec103-otfabric` | every IEC 103 feature, including `broadcastClockSync`, `genericServices`, `disturbanceList`, `disturbanceData` and `disturbanceDataServer` (the fixture's records, tags and values) |
| `iec104-otfabric` | every feature of the IEC 104 table |

How they differ from the references in detail is in
[own/go-iec60870-5/README.md](../own/go-iec60870-5/README.md).

## Rules for consumers

- Read the capabilities from the image under test, not from this page.
- Skip, do not fail, a scenario that needs a feature the adapter declares
  `false`.
- Count independent implementations by `upstream.independentEngine`.
