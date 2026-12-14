// SPDX-License-Identifier: MIT
//
// Codec-only check of roboplc/iec60870-5 (docs/CODEC_CHECK.md). The library
// has no station, only telegrams, so this tool exercises its codec alone:
//
//   codec decode <iec104|iec101> [sizes]   frames (hex, one per line) on
//       stdin; one line per frame on stdout: {"ok":true,"asdu":<ASDU
//       document>} or {"ok":false,"error":{"code","message"}}
//   codec encode <iec104|iec101> [sizes]   ASDU documents (one per line) on
//       stdin; one line per document on stdout: {"ok":true,"frame":<hex>,
//       "elementSize":n} or {"ok":false,"error":...}
//   codec print-capabilities
//
// sizes (IEC 101 only, the link flags of docs/CONTAINER_CONTRACT.md):
// --link-address-size N (0..2, default 1), --cot-size N (1..2, default 1),
// --ca-size N (1..2, default 1), --ioa-size N (1..3, default 2).
//
// Error codes: "unsupported" (a type the library or this tool does not
// model), "malformed" (the library refused the frame or the document).
// Usage errors exit 2. The tool reads every value from the library's own
// decoded types and builds every frame with the library; it parses no
// octet of an ASDU itself. Where the library hands over a value in a form
// the ASDU document does not have, the conversion is noted at the place.

use std::io::{self, BufRead, Cursor, Write};
use std::process::exit;

use iec60870_5::telegram101::{Config, Telegram101};
use iec60870_5::telegram104::{Telegram104, Telegram104_I};
use iec60870_5::types::datatype::*;
use iec60870_5::types::time::CP56Time2a;
use iec60870_5::types::{COT, DataBuffer, Iou};
use serde_json::{Map, Value, json};

const UPSTREAM: &str = "ba53218";
const REVISION: &str = "ba53218f21b5bcd52e25c82748878490469698e0";

#[derive(Clone, Copy, PartialEq)]
enum Std {
    Iec104,
    Iec101,
}

struct Opts {
    std: Std,
    link: u8,
    cot: u8,
    ca: u8,
    ioa: u8,
}

fn usage(msg: &str) -> ! {
    eprintln!("codec: {msg}");
    eprintln!("usage: codec decode|encode iec104|iec101 [--link-address-size N --cot-size N --ca-size N --ioa-size N]");
    eprintln!("       codec print-capabilities");
    exit(2)
}

fn parse_opts(args: &[String]) -> Opts {
    let std = match args.first().map(String::as_str) {
        Some("iec104") => Std::Iec104,
        Some("iec101") => Std::Iec101,
        _ => usage("the standard is iec104 or iec101"),
    };
    let mut o = Opts { std, link: 1, cot: 1, ca: 1, ioa: 2 };
    let mut i = 1;
    while i < args.len() {
        if std == Std::Iec104 {
            usage(&format!("unknown flag for iec104: {}", args[i]));
        }
        let v: u8 = args
            .get(i + 1)
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| usage(&format!("{} needs a number", args[i])));
        match args[i].as_str() {
            "--link-address-size" if v <= 2 => o.link = v,
            "--cot-size" if (1..=2).contains(&v) => o.cot = v,
            "--ca-size" if (1..=2).contains(&v) => o.ca = v,
            "--ioa-size" if (1..=3).contains(&v) => o.ioa = v,
            f => usage(&format!("unknown flag or value: {f} {v}")),
        }
        i += 2;
    }
    o
}

fn config(o: &Opts) -> Config {
    Config::new()
        .with_link_address_len(o.link)
        .with_originator_address_len(o.cot - 1)
        .with_adsu_address_len(o.ca)
        .with_iou_address_len(o.ioa)
}

fn err(code: &str, message: impl std::fmt::Display) -> Value {
    json!({"ok": false, "error": {"code": code, "message": message.to_string()}})
}

// ── Decode ──────────────────────────────────────────────────────────────

// The parts of a decoded telegram the ASDU document has, from either
// standard.
struct Asdu<'a> {
    data_type: DataType,
    cot: COT,
    negative: bool,
    test: bool,
    originator: u16,
    ca: u16,
    sequence: bool,
    iou: &'a [Iou],
}

fn decode_line(o: &Opts, hex: &str) -> Value {
    let Some(bytes) = unhex(hex) else {
        return err("malformed", "not hex");
    };
    match o.std {
        Std::Iec104 => match Telegram104::read(Cursor::new(&bytes)) {
            Ok(Telegram104::I(t)) => document(&Asdu {
                data_type: t.data_type(),
                cot: t.cot(),
                negative: t.is_negative(),
                test: t.is_test(),
                originator: u16::from(t.originator()),
                ca: t.adsu(),
                sequence: t.is_sequental(),
                iou: t.iou(),
            }),
            Ok(_) => err("malformed", "not an I frame"),
            Err(e) => refused(&bytes, 6, e),
        },
        Std::Iec101 => match Telegram101::read(Cursor::new(&bytes), config(o)) {
            Ok(t) if !t.is_fixed() && !t.is_ack_only() => document(&Asdu {
                data_type: t.data_type(),
                cot: t.cot(),
                negative: t.is_negative(),
                test: t.is_test(),
                originator: t.originator(),
                ca: t.adsu(),
                sequence: t.is_sequental(),
                iou: t.iou(),
            }),
            Ok(_) => err("malformed", "not a frame with an ASDU"),
            Err(e) => refused(&bytes, 5 + usize::from(o.link), e),
        },
    }
}

// refused: a frame the library did not decode. A type identification the
// library has no DataType for is "unsupported"; anything else "malformed".
fn refused(bytes: &[u8], type_at: usize, e: iec60870_5::Error) -> Value {
    match bytes.get(type_at) {
        Some(&t) if DataType::try_from(t).is_err() => err("unsupported", format!("type {t}: {e}")),
        _ => err("malformed", e),
    }
}

fn document(a: &Asdu) -> Value {
    let type_id = a.data_type as u8;
    let mut objects = Vec::new();
    for iou in a.iou {
        let mut obj = Map::new();
        obj.insert("ioa".into(), json!(iou.address()));
        if !object(a.data_type, iou.value(), &mut obj) {
            return err("unsupported", format!("type {type_id} ({:?}) is not in the ASDU documents", a.data_type));
        }
        objects.push(Value::Object(obj));
    }
    json!({"ok": true, "asdu": {
        "type": format!("{:?}", a.data_type), "typeId": type_id,
        "cot": a.cot as u8, "negative": a.negative, "test": a.test,
        "originator": a.originator, "commonAddress": a.ca,
        "sequence": a.sequence, "count": a.iou.len(), "objects": objects,
    }})
}

fn qds(q: &QDS) -> Value {
    let mut v = Vec::new();
    for (on, name) in [(q.ov, "OV"), (q.bl, "BL"), (q.sb, "SB"), (q.nt, "NT"), (q.iv, "IV")] {
        if on {
            v.push(name);
        }
    }
    json!(v)
}

fn siq_quality(iv: bool, nt: bool, sb: bool, bl: bool) -> Value {
    qds(&QDS { iv, nt, sb, bl, ov: false })
}

fn time(obj: &mut Map<String, Value>, t: &CP56Time2a) {
    // The document's time is UTC, YYYY-MM-DDTHH:MM:SS.mmmZ; the two-digit
    // year of CP56Time2a is taken in 2000..2099, as the adapters do.
    obj.insert(
        "time".into(),
        json!(format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
            2000 + u32::from(t.year),
            t.month,
            t.day,
            t.hour,
            t.min,
            t.ms / 1000,
            t.ms % 1000
        )),
    );
    if t.iv {
        obj.insert("timeInvalid".into(), json!(true));
    }
}

// i7: the 7-bit two's complement value of a step position (IEC 60870-5-101
// 7.2.6.5, VTI: I7[1..7] -64..63). The library hands over the seven bits
// as an unsigned number.
fn i7(v: u8) -> i16 {
    let v = i16::from(v & 0x7f);
    if v >= 64 { v - 128 } else { v }
}

fn command(obj: &mut Map<String, Value>, se: &SelectExecute, qu: u8) {
    obj.insert("select".into(), json!(*se == SelectExecute::Select));
    obj.insert("qualifier".into(), json!(qu));
}

fn set(obj: &mut Map<String, Value>, k: &str, v: Value) {
    obj.insert(k.into(), v);
}

// object adds the fields of one information object of type t; false for a
// type the ASDU documents do not have.
fn object(t: DataType, b: DataBuffer, obj: &mut Map<String, Value>) -> bool {
    use DataType as D;
    match t {
        D::M_SP_NA_1 => {
            let x = M_SP_NA_1::from(b);
            set(obj, "value", json!(x.siq.spi == SPI::On));
            set(obj, "quality", siq_quality(x.siq.iv, x.siq.nt, x.siq.sb, x.siq.bl));
        }
        D::M_SP_TB_1 => {
            let x = M_SP_TB_1::from(b);
            set(obj, "value", json!(x.siq.spi == SPI::On));
            set(obj, "quality", siq_quality(x.siq.iv, x.siq.nt, x.siq.sb, x.siq.bl));
            time(obj, &x.time);
        }
        D::M_DP_NA_1 => {
            let x = M_DP_NA_1::from(b);
            set(obj, "value", json!(x.diq.dpi as u8));
            set(obj, "quality", siq_quality(x.diq.iv, x.diq.nt, x.diq.sb, x.diq.bl));
        }
        D::M_DP_TB_1 => {
            let x = M_DP_TB_1::from(b);
            set(obj, "value", json!(x.diq.dpi as u8));
            set(obj, "quality", siq_quality(x.diq.iv, x.diq.nt, x.diq.sb, x.diq.bl));
            time(obj, &x.time);
        }
        D::M_ST_NA_1 => {
            let x = M_ST_NA_1::from(b);
            set(obj, "value", json!(i7(x.vti.value)));
            set(obj, "transient", json!(x.vti.transient));
            set(obj, "quality", qds(&x.vti.qds));
        }
        D::M_ST_TB_1 => {
            // The library hands over the whole VTI octet here (vti_value):
            // bits 1..7 are the value, bit 8 the transient state.
            let x = M_ST_TB_1::from(b);
            set(obj, "value", json!(i7(x.vti_value)));
            set(obj, "transient", json!(x.vti_value & 0x80 != 0));
            set(obj, "quality", qds(&x.qds));
            time(obj, &x.time);
        }
        D::M_BO_NA_1 => {
            let x = M_BO_NA_1::from(b);
            set(obj, "value", json!(x.bsi.value));
            set(obj, "quality", qds(&x.qds));
        }
        D::M_BO_TB_1 => {
            let x = M_BO_TB_1::from(b);
            set(obj, "value", json!(x.bsi.value));
            set(obj, "quality", qds(&x.qds));
            time(obj, &x.time);
        }
        D::M_ME_NA_1 => {
            let x = M_ME_NA_1::from(b);
            nva(obj, x.nva.value);
            set(obj, "quality", qds(&x.qds));
        }
        D::M_ME_TD_1 => {
            let x = M_ME_TD_1::from(b);
            nva(obj, x.nva.value);
            set(obj, "quality", qds(&x.qds));
            time(obj, &x.time);
        }
        D::M_ME_NB_1 => {
            let x = M_ME_NB_1::from(b);
            set(obj, "value", json!(x.sva.value as i16));
            set(obj, "quality", qds(&x.qds));
        }
        D::M_ME_TE_1 => {
            let x = M_ME_TE_1::from(b);
            set(obj, "value", json!(x.sva.value as i16));
            set(obj, "quality", qds(&x.qds));
            time(obj, &x.time);
        }
        D::M_ME_NC_1 => {
            let x = M_ME_NC_1::from(b);
            set(obj, "value", json!(f64::from(x.r32.value)));
            set(obj, "quality", qds(&x.qds));
        }
        D::M_ME_TF_1 => {
            let x = M_ME_TF_1::from(b);
            set(obj, "value", json!(f64::from(x.r32.value)));
            set(obj, "quality", qds(&x.qds));
            time(obj, &x.time);
        }
        D::M_IT_NA_1 => {
            let x = M_IT_NA_1::from(b);
            counter(obj, x.bcr.value, &x.seq_qd);
        }
        D::M_IT_TB_1 => {
            let x = M_IT_TB_1::from(b);
            counter(obj, x.bcr.value, &x.seq_qd);
            time(obj, &x.time);
        }
        D::C_SC_NA_1 => {
            let x = C_SC_NA_1::from(b);
            set(obj, "value", json!(x.sco.scs == SPI::On));
            command(obj, &x.sco.se, u8::from(x.sco.qu));
        }
        D::C_SC_TA_1 => {
            let x = C_SC_TA_1::from(b);
            set(obj, "value", json!(x.sco.scs == SPI::On));
            command(obj, &x.sco.se, u8::from(x.sco.qu));
            time(obj, &x.time);
        }
        D::C_DC_NA_1 => {
            let x = C_DC_NA_1::from(b);
            set(obj, "value", json!(x.dco.dcs as u8));
            command(obj, &x.dco.se, u8::from(x.dco.qu));
        }
        D::C_DC_TA_1 => {
            let x = C_DC_TA_1::from(b);
            set(obj, "value", json!(x.dco.dcs as u8));
            command(obj, &x.dco.se, u8::from(x.dco.qu));
            time(obj, &x.time);
        }
        D::C_RC_NA_1 => {
            let x = C_RC_NA_1::from(b);
            set(obj, "value", json!(x.rco.rcs as u8));
            command(obj, &x.rco.se, u8::from(x.rco.qu));
        }
        D::C_RC_TA_1 => {
            let x = C_RC_TA_1::from(b);
            set(obj, "value", json!(x.rco.rcs as u8));
            command(obj, &x.rco.se, u8::from(x.rco.qu));
            time(obj, &x.time);
        }
        D::C_SE_NA_1 => {
            let x = C_SE_NA_1::from(b);
            nva(obj, x.nva.value);
            command(obj, &x.qos.se, x.qos.ql.ql);
        }
        D::C_SE_TA_1 => {
            let x = C_SE_TA_1::from(b);
            nva(obj, x.nva.value);
            command(obj, &x.qos.se, x.qos.ql.ql);
            time(obj, &x.time);
        }
        D::C_SE_NB_1 => {
            let x = C_SE_NB_1::from(b);
            set(obj, "value", json!(x.sva.value as i16));
            command(obj, &x.qos.se, x.qos.ql.ql);
        }
        D::C_SE_TB_1 => {
            let x = C_SE_TB_1::from(b);
            set(obj, "value", json!(x.sva.value as i16));
            command(obj, &x.qos.se, x.qos.ql.ql);
            time(obj, &x.time);
        }
        D::C_SE_NC_1 => {
            let x = C_SE_NC_1::from(b);
            set(obj, "value", json!(f64::from(x.r32.value)));
            command(obj, &x.qos.se, x.qos.ql.ql);
        }
        D::C_SE_TC_1 => {
            let x = C_SE_TC_1::from(b);
            set(obj, "value", json!(f64::from(x.r32.value)));
            command(obj, &x.qos.se, x.qos.ql.ql);
            time(obj, &x.time);
        }
        // The qualifier octets below are the library's own encoding of
        // what it decoded: its types model them as enums.
        D::C_IC_NA_1 => set(obj, "qoi", json!(DataBuffer::from(C_IC_NA_1::from(b))[0])),
        D::C_CI_NA_1 => set(obj, "qcc", json!(DataBuffer::from(C_CI_NA_1::from(b))[0])),
        D::M_EI_NA_1 => set(obj, "coi", json!(DataBuffer::from(M_EI_NA_1::from(b))[0])),
        D::C_RD_NA_1 => {}
        D::C_CS_NA_1 => time(obj, &C_CS_NA_1::from(b).time),
        D::C_TS_TA_1 => {
            let x = C_TS_TA_1::from(b);
            set(obj, "counter", json!(x.tsc));
            time(obj, &x.time);
        }
        D::C_TS_NA_1 => {
            // The library keeps the pattern private: its own encoding of
            // what it decoded, as a 16-bit number of the two octets.
            let e = DataBuffer::from(C_TS_NA_1::from(b));
            set(obj, "fbp", json!(u16::from_le_bytes([e[0], e[1]])));
        }
        _ => return false,
    }
    true
}

fn nva(obj: &mut Map<String, Value>, raw: u16) {
    let v = raw as i16;
    set(obj, "value", json!(v));
    set(obj, "normalized", json!(f64::from(v) / 32768.0));
}

fn counter(obj: &mut Map<String, Value>, value: u32, q: &SeqQD) {
    set(obj, "value", json!(value as i32));
    set(obj, "sequence", json!(q.seq));
    let mut f = Vec::new();
    for (on, name) in [(q.cy, "CY"), (q.ca, "CA"), (q.iv, "IV")] {
        if on {
            f.push(name);
        }
    }
    set(obj, "quality", json!(f));
}

// ── Encode ──────────────────────────────────────────────────────────────

fn encode_line(o: &Opts, line: &str) -> Value {
    let doc: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return err("malformed", e),
    };
    let type_id = doc["typeId"].as_u64().unwrap_or(0);
    let Ok(t) = u8::try_from(type_id).map_err(|_| ()).and_then(|v| DataType::try_from(v).map_err(|_| ())) else {
        return err("unsupported", format!("type {type_id}"));
    };
    let Ok(cot) = COT::try_from(doc["cot"].as_u64().unwrap_or(0) as u8) else {
        return err("malformed", "cot");
    };
    let ca = doc["commonAddress"].as_u64().unwrap_or(0) as u16;
    let mut iou = Vec::new();
    let objects = doc["objects"].as_array().cloned().unwrap_or_default();
    for obj in &objects {
        match buffer(t, obj) {
            Some(b) => iou.push(Iou::new(obj["ioa"].as_u64().unwrap_or(0) as u32, b)),
            None => return err("unsupported", format!("type {type_id} ({t:?}) is not in the ASDU documents")),
        }
    }
    let seq = doc["sequence"].as_bool().unwrap_or(false);
    let negative = doc["negative"].as_bool().unwrap_or(false);
    let test = doc["test"].as_bool().unwrap_or(false);
    let originator = doc["originator"].as_u64().unwrap_or(0);
    let mut out = Vec::new();
    let written = match o.std {
        Std::Iec104 => {
            let mut f = Telegram104_I::new(t, cot, ca).with_iou(iou).with_originator(originator as u8);
            if seq {
                f = f.with_seq();
            }
            if negative {
                f = f.with_negative();
            }
            if test {
                f = f.with_test();
            }
            Telegram104::from(f).write(&mut out)
        }
        Std::Iec101 => {
            let mut f = Telegram101::new(t, cot, ca, config(o)).with_iou(iou).with_originator(originator as u16);
            if seq {
                f = f.with_seq();
            }
            if negative {
                f = f.with_negative();
            }
            if test {
                f = f.with_test();
            }
            f.write(&mut out)
        }
    };
    match written {
        Ok(()) => json!({"ok": true, "frame": hexs(&out), "elementSize": t.size()}),
        Err(e) => err("malformed", e),
    }
}

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn n(v: &Value) -> i64 {
    v.as_i64().unwrap_or(0)
}
fn f(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

fn quality(obj: &Value) -> QDS {
    let has = |q: &str| obj["quality"].as_array().is_some_and(|a| a.iter().any(|x| x == q));
    QDS { iv: has("IV"), nt: has("NT"), sb: has("SB"), bl: has("BL"), ov: has("OV") }
}

fn siq(obj: &Value) -> SIQ {
    let q = quality(obj);
    SIQ { iv: q.iv, nt: q.nt, sb: q.sb, bl: q.bl, spi: if b(&obj["value"]) { SPI::On } else { SPI::Off } }
}

fn diq(obj: &Value) -> DIQ {
    let q = quality(obj);
    DIQ { iv: q.iv, nt: q.nt, sb: q.sb, bl: q.bl, dpi: DPI::from(n(&obj["value"]) as u8) }
}

fn vti(obj: &Value) -> VTI {
    VTI { value: (n(&obj["value"]) as u8) & 0x7f, transient: b(&obj["transient"]), qds: quality(obj) }
}

fn seq_qd(obj: &Value) -> SeqQD {
    let has = |q: &str| obj["quality"].as_array().is_some_and(|a| a.iter().any(|x| x == q));
    SeqQD { iv: has("IV"), ca: has("CA"), cy: has("CY"), seq: n(&obj["sequence"]) as u8 }
}

// cp56: the CP56Time2a of the document's time. The document has no day of
// the week and no summer-time bit: the library's defaults are used, and the
// check does not compare those bits (docs/CODEC_CHECK.md).
fn cp56(obj: &Value) -> Option<CP56Time2a> {
    let s = obj["time"].as_str()?;
    let num = |a: usize, b: usize| s.get(a..b).and_then(|x| x.parse::<u16>().ok());
    Some(CP56Time2a {
        ms: num(17, 19)? * 1000 + num(20, 23)?,
        iv: b(&obj["timeInvalid"]),
        min: num(14, 16)? as u8,
        su: false,
        hour: num(11, 13)? as u8,
        dow: Default::default(),
        day: num(8, 10)? as u8,
        month: num(5, 7)? as u8,
        year: (num(0, 4)? % 100) as u8,
    })
}

fn se(obj: &Value) -> SelectExecute {
    if b(&obj["select"]) { SelectExecute::Select } else { SelectExecute::Execute }
}

fn qos(obj: &Value) -> QOS {
    QOS { se: se(obj), ql: QL { ql: n(&obj["qualifier"]) as u8 } }
}

// buffer: the library's encoding of one information object of type t.
fn buffer(t: DataType, o: &Value) -> Option<DataBuffer> {
    use DataType as D;
    let qu = || QU::from(n(&o["qualifier"]) as u8);
    let v = &o["value"];
    Some(match t {
        D::M_SP_NA_1 => M_SP_NA_1 { siq: siq(o) }.into(),
        D::M_SP_TB_1 => M_SP_TB_1 { siq: siq(o), time: cp56(o)? }.into(),
        D::M_DP_NA_1 => M_DP_NA_1 { diq: diq(o) }.into(),
        D::M_DP_TB_1 => M_DP_TB_1 { diq: diq(o), time: cp56(o)? }.into(),
        D::M_ST_NA_1 => M_ST_NA_1 { vti: vti(o) }.into(),
        D::M_ST_TB_1 => {
            let x = vti(o);
            M_ST_TB_1 { vti_value: x.value | (u8::from(x.transient) << 7), qds: quality(o), time: cp56(o)? }.into()
        }
        D::M_BO_NA_1 => M_BO_NA_1 { bsi: BSI { value: n(v) as u32 }, qds: quality(o) }.into(),
        D::M_BO_TB_1 => M_BO_TB_1 { bsi: BSI { value: n(v) as u32 }, qds: quality(o), time: cp56(o)? }.into(),
        D::M_ME_NA_1 => M_ME_NA_1 { nva: NVA { value: n(v) as i16 as u16 }, qds: quality(o) }.into(),
        D::M_ME_TD_1 => M_ME_TD_1 { nva: NVA { value: n(v) as i16 as u16 }, qds: quality(o), time: cp56(o)? }.into(),
        D::M_ME_NB_1 => M_ME_NB_1 { sva: SVA { value: n(v) as i16 as u16 }, qds: quality(o) }.into(),
        D::M_ME_TE_1 => M_ME_TE_1 { sva: SVA { value: n(v) as i16 as u16 }, qds: quality(o), time: cp56(o)? }.into(),
        D::M_ME_NC_1 => M_ME_NC_1 { r32: R32 { value: f(v) }, qds: quality(o) }.into(),
        D::M_ME_TF_1 => M_ME_TF_1 { r32: R32 { value: f(v) }, qds: quality(o), time: cp56(o)? }.into(),
        D::M_IT_NA_1 => M_IT_NA_1 { bcr: BCR { value: n(v) as i32 as u32 }, seq_qd: seq_qd(o) }.into(),
        D::M_IT_TB_1 => M_IT_TB_1 { bcr: BCR { value: n(v) as i32 as u32 }, seq_qd: seq_qd(o), time: cp56(o)? }.into(),
        D::C_SC_NA_1 => C_SC_NA_1 { sco: SCO { se: se(o), qu: qu(), scs: if b(v) { SPI::On } else { SPI::Off } } }.into(),
        D::C_SC_TA_1 => C_SC_TA_1 {
            sco: SCO { se: se(o), qu: qu(), scs: if b(v) { SPI::On } else { SPI::Off } },
            time: cp56(o)?,
        }
        .into(),
        D::C_DC_NA_1 => C_DC_NA_1 { dco: DCO { se: se(o), qu: qu(), dcs: DPI::from(n(v) as u8) } }.into(),
        D::C_DC_TA_1 => C_DC_TA_1 { dco: DCO { se: se(o), qu: qu(), dcs: DPI::from(n(v) as u8) }, time: cp56(o)? }.into(),
        D::C_RC_NA_1 => C_RC_NA_1 { rco: RCO { se: se(o), qu: qu(), rcs: RCS::from(n(v) as u8) } }.into(),
        D::C_RC_TA_1 => C_RC_TA_1 { rco: RCO { se: se(o), qu: qu(), rcs: RCS::from(n(v) as u8) }, time: cp56(o)? }.into(),
        D::C_SE_NA_1 => C_SE_NA_1 { nva: NVA { value: n(v) as i16 as u16 }, qos: qos(o) }.into(),
        D::C_SE_TA_1 => C_SE_TA_1 { nva: NVA { value: n(v) as i16 as u16 }, qos: qos(o), time: cp56(o)? }.into(),
        D::C_SE_NB_1 => C_SE_NB_1 { sva: SVA { value: n(v) as i16 as u16 }, qos: qos(o) }.into(),
        D::C_SE_TB_1 => C_SE_TB_1 { sva: SVA { value: n(v) as i16 as u16 }, qos: qos(o), time: cp56(o)? }.into(),
        D::C_SE_NC_1 => C_SE_NC_1 { r32: R32 { value: f(v) }, qos: qos(o) }.into(),
        D::C_SE_TC_1 => C_SE_TC_1 { r32: R32 { value: f(v) }, qos: qos(o), time: cp56(o)? }.into(),
        D::C_IC_NA_1 => C_IC_NA_1 { qoi: QOI::from(n(&o["qoi"]) as u8) }.into(),
        D::C_CI_NA_1 => {
            let mut raw: DataBuffer = [0; 12];
            raw[0] = n(&o["qcc"]) as u8;
            C_CI_NA_1::from(raw).into()
        }
        D::M_EI_NA_1 => {
            let mut raw: DataBuffer = [0; 12];
            raw[0] = n(&o["coi"]) as u8;
            M_EI_NA_1::from(raw).into()
        }
        D::C_RD_NA_1 => C_RD_NA_1::default().into(),
        D::C_CS_NA_1 => C_CS_NA_1 { time: cp56(o)? }.into(),
        D::C_TS_TA_1 => C_TS_TA_1 { tsc: n(&o["counter"]) as u16, time: cp56(o)? }.into(),
        D::C_TS_NA_1 => C_TS_NA_1::default().into(),
        _ => return None,
    })
}

// ── Main ────────────────────────────────────────────────────────────────

fn unhex(s: &str) -> Option<Vec<u8>> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn hexs(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or_else(|| usage("no command"));
    if cmd == "print-capabilities" {
        println!(
            "{}",
            json!({"schemaVersion": "1.0", "codec": "roboplc", "upstream": UPSTREAM,
                   "name": "roboplc/iec60870-5", "revision": REVISION,
                   "license": "LicenseRef-Bohemia-Automation",
                   "standards": ["iec101", "iec104"], "commands": ["decode", "encode"]})
        );
        return;
    }
    let o = parse_opts(&args[1..]);
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line.unwrap_or_else(|e| usage(&format!("stdin: {e}")));
        if line.trim().is_empty() {
            continue;
        }
        // A panic of the library on one input is that input's failure.
        let out = std::panic::catch_unwind(|| match cmd {
            "decode" => decode_line(&o, &line),
            "encode" => encode_line(&o, &line),
            _ => usage(&format!("unknown command {cmd}")),
        })
        .unwrap_or_else(|_| err("malformed", "the library panicked"));
        writeln!(stdout, "{out}").unwrap_or_else(|e| usage(&format!("stdout: {e}")));
    }
}
