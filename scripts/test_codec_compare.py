# SPDX-License-Identifier: MIT
"""Unit tests of scripts/codec_compare.py and the frame cutter of
scripts/frame-relay.py (docs/CODEC_CHECK.md)."""

import importlib.util
import os
import tempfile
import unittest

import codec_compare as cc

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("frame_relay", os.path.join(HERE, "frame-relay.py"))
relay = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(relay)


class Cutter(unittest.TestCase):
    def test_iec104_frames_and_rest(self):
        cut = relay.cutter("iec104", 1)
        s_frame = bytes.fromhex("68040100 0200".replace(" ", ""))
        i_frame = bytes.fromhex("680e0000000001010300010064000001")
        frames, rest, junk = cut(s_frame + i_frame[:5])
        self.assertEqual(frames, [s_frame])
        self.assertEqual(rest, i_frame[:5])
        self.assertEqual(junk, b"")
        frames, rest, _ = cut(rest + i_frame[5:])
        self.assertEqual(frames, [i_frame])
        self.assertEqual(rest, b"")

    def test_iec104_junk(self):
        frames, rest, junk = relay.cutter("iec104", 1)(b"\x00\x01" + bytes.fromhex("680443000000"))
        self.assertEqual(junk, b"\x00\x01")
        self.assertEqual(len(frames), 1)
        self.assertEqual(rest, b"")

    def test_iec101_fixed_variable_single(self):
        fixed = bytes.fromhex("100b010c16")
        single = b"\xe5"
        var = bytes.fromhex("680909680801640103010100000e16")
        frames, rest, junk = relay.cutter("iec101", 1)(fixed + single + var)
        self.assertEqual(frames, [fixed, single, var])
        self.assertEqual((rest, junk), (b"", b""))

    def test_iec101_link_address_size(self):
        fixed = bytes.fromhex("100b0100" + "0c16")
        frames, rest, _ = relay.cutter("iec101", 2)(fixed)
        self.assertEqual(frames, [fixed])
        frames, rest, _ = relay.cutter("iec101", 0)(bytes.fromhex("100b0b16"))
        self.assertEqual(len(frames), 1)


class Compare(unittest.TestCase):
    def test_same(self):
        self.assertTrue(cc.same(0.1, 0.10000000149011612))  # one 32-bit float
        self.assertFalse(cc.same(0.1, 0.2))
        self.assertFalse(cc.same(True, 1))
        self.assertTrue(cc.same(["IV", "NT"], ["NT", "IV"]))

    def test_differences(self):
        want = {"type": "M_SP_NA_1", "typeId": 1, "cot": 3, "negative": False, "test": False,
                "originator": 0, "commonAddress": 1, "sequence": False, "count": 1,
                "objects": [{"ioa": 100, "value": True, "quality": []}]}
        self.assertEqual(cc.differences(want, dict(want)), [])
        got = dict(want, negative=True, objects=[{"ioa": 100, "value": False, "quality": []}])
        self.assertEqual(cc.differences(want, got),
                         ["negative True, client False", "object 0 value False, client True"])
        self.assertEqual(cc.differences(want, dict(want, objects=[])), ["0 objects, client 1"])

    def test_masked_cp56(self):
        # M_SP_TB_1, IEC 104: header 6 octets, IOA 3, SIQ 1, CP56 7; DOW in
        # octet 5 of the time (bits 6..8), SU in octet 4 (bit 8).
        time = bytes.fromhex("e8030a8bf5ac1a")  # ms 1000, min 10, SU|hour 11, DOW 5|day 21, month 12, year 26
        asdu = bytes.fromhex("1e0103000100") + bytes.fromhex("640000") + b"\x01" + time
        doc = {"sequence": False, "objects": [{"time": "x"}]}
        got = cc.masked(asdu, "iec104", None, 8, doc)
        self.assertEqual(got[-4], 0x0b)
        self.assertEqual(got[-3], 0x15)
        self.assertEqual(got[:-4], asdu[:-4])
        # No time: unchanged.
        self.assertEqual(cc.masked(asdu, "iec104", None, 8, {"objects": [{}]}), asdu)

    def test_masked_iec101_sizes_and_sequence(self):
        sizes = {"link": 1, "cot": 1, "ca": 1, "ioa": 2}
        elem = b"\x01" + bytes.fromhex("0000008fff0c1a")
        # type, VSQ (SQ=1, 2 objects), COT, CA; one IOA; two elements.
        asdu = bytes.fromhex("1e820301" "6400") + elem + elem
        doc = {"sequence": True, "objects": [{"time": "x"}, {"time": "y"}]}
        got = cc.masked(asdu, "iec101", sizes, 8, doc)
        # Element 0 at 6, its time at 7: hour (SU) at 10, day (DOW) at 11.
        self.assertEqual((got[10], got[11]), (0x0f, 0x1f))
        self.assertEqual((got[18], got[19]), (0x0f, 0x1f))
        self.assertEqual(got[:10], asdu[:10])

    def test_case_sizes(self):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "1.flags")
            self.assertEqual(cc.case_sizes(p), {"link": 1, "cot": 1, "ca": 1, "ioa": 2})
            with open(p, "w") as f:
                f.write("--link-address 3 --link-address-size 2 --cot-size 2 --ioa-size 3\n")
            self.assertEqual(cc.case_sizes(p), {"link": 2, "cot": 2, "ca": 1, "ioa": 3})

    def test_known_differences(self):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "k.tsv")
            with open(p, "w") as f:
                f.write("# comment\n")
                f.write("c\tv1\tiec104\t^decode X\ttext\tw-104\thttps://e/1\n")
                f.write("c\tv1\t*\t^encode Y\ttext\tw-all\thttps://e/2\n")
                f.write("c\tv2\t*\t^.\ttext\tw-old\thttps://e/3\n")
                f.write("d\tv1\t*\t^.\ttext\tw-other\thttps://e/4\n")
            self.assertEqual([w for _, w in cc.known_differences(p, "c", "v1", "iec104")], ["w-104", "w-all"])
            self.assertEqual([w for _, w in cc.known_differences(p, "c", "v1", "iec101")], ["w-all"])
            self.assertEqual(cc.known_differences("", "c", "v1", "iec101"), [])

    def test_asdu_frames(self):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "1.frames")
            with open(p, "w") as f:
                f.write("2 s2c 680e0000000001010300010064000001\n")
                f.write("1 s2c 68040100 0200\n".replace("0100 0200", "01000200"))  # S frame
                f.write("1 c2s 680e0000000064010600010000000014\n")
                f.write("1 s2c 680e0000000064010700010000000014\n")
                f.write("1 s2c junk 0001\n")
            got = cc.asdu_frames(p, "iec104")
            self.assertEqual([g[6] for g in got], [100, 1])  # connection 1 first, I frames only


if __name__ == "__main__":
    unittest.main()
