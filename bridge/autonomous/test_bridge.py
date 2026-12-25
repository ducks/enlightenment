"""Offline boundary tests. No SDK call reaches a transport."""

import unittest
from unittest.mock import Mock, patch, MagicMock
import bridge as b


class Adapter(unittest.TestCase):
    def setUp(self):
        self.env = dict(
            AUTONOMOUS_TARGET="desk",
            AUTONOMOUS_ADDRESS="192.168.1.12",
            AUTONOMOUS_HARDWARE_ENABLED="true",
            AUTONOMOUS_SESSION="1234567890123",
        )
        self.info = dict(
            name="desk", address="192.168.1.12", model="lamp", virtual=False
        )
        self.conn = Mock()
        self.conn.services.return_value = ["body/mood", "voice/say"]
        self.conn.topics.return_value = [
            {"topic": t}
            for t in (
                "light/request",
                "expression/state",
                "room/presence",
                "voice/heard",
            )
        ]
        self.conn.server_info = dict(
            name="lamp-bridge",
            metadata=dict(robot_kind="lamp", bus_root="/run/pai-bus"),
            sessionId=self.env["AUTONOMOUS_SESSION"],
        )

    def test_explicit_only(self):
        for k in self.env:
            with self.assertRaises((KeyError, ValueError)):
                b.physical(self.info, {a: v for a, v in self.env.items() if a != k})
        for change in [
            dict(name="other"),
            dict(virtual=True),
            dict(model="other"),
            dict(address="127.0.0.1"),
        ]:
            with self.assertRaises(ValueError):
                b.physical(self.info | change, self.env)
        self.assertEqual(b.physical(self.info, self.env), ("192.168.1.12", 8765))
        with self.assertRaises(ValueError):
            b.simulator(self.info, "desk")
        with self.assertRaises(ValueError):
            b.simulator(
                self.info | {"virtual": True, "address": "192.168.1.12:8765"}, "desk"
            )

    def test_live_identity(self):
        b.verify(b.PHYSICAL, self.conn, self.env)
        with self.assertRaises(ValueError):
            b.verify(b.SDK, self.conn, self.env)
        for key in ["robot_kind", "bus_root"]:
            with (
                self.assertRaises(ValueError),
                patch.dict(self.conn.server_info["metadata"], {key: "wrong"}),
            ):
                b.verify(b.PHYSICAL, self.conn, self.env)
        with self.assertRaises(ValueError):
            b.verify(
                b.PHYSICAL,
                self.conn,
                self.env | {"AUTONOMOUS_SESSION": "0000000000000"},
            )

    def test_arbitration(self):
        for shown, status in [
            (True, "completed"),
            (False, "rejected"),
            (None, "unknown"),
        ]:
            self.conn.light.return_value.shown = shown
            report = b.execute(self.conn, b.PHYSICAL, "dim")["report"]
            self.assertEqual(report["status"], status)
            self.assertEqual(report["reading"], "output_active" if shown else None)
            self.conn.light.assert_called_with("warm", 1, seconds=3)
        self.conn.gesture.return_value = {"sent": True}
        self.assertEqual(
            b.execute(self.conn, b.PHYSICAL, "nod")["report"]["status"], "accepted"
        )

    @patch.dict("os.environ", {}, clear=True)
    def test_permission(self):
        for op in ["down", "presence", "listen", {"say": "Hi"}]:
            self.assertEqual(
                b.execute(self.conn, b.PHYSICAL, op)["report"]["status"], "unsupported"
            )
        self.conn.say.assert_not_called()
        self.conn.latest.assert_not_called()
        self.conn.listen.assert_not_called()

    @patch.dict(
        "os.environ",
        {"AUTONOMOUS_MICROPHONE_ENABLED": "true", "AUTONOMOUS_VOICE_ENABLED": "true"},
    )
    def test_voice(self):
        self.conn.listen.return_value = [
            {"finished": False, "text": "Hi"},
            {"finished": True, "text": "Hello"},
        ]
        self.assertEqual(b.execute(self.conn, b.PHYSICAL, "listen")["text"], "Hello")
        b.execute(self.conn, b.PHYSICAL, {"say": "Hello"})
        self.conn.say.assert_called_once_with("Hello", retries=0, timeout=12)

    @patch.dict("os.environ", {"AUTONOMOUS_CAMERA_ENABLED": "true"})
    def test_luma(self):
        self.conn.topics.return_value.extend(
            [{"topic": "eyes/light"}, {"topic": "voice/privacy"}]
        )
        self.conn.light.return_value.shown = True
        yes = [{}, {"permitted": True}]
        self.conn.listen.side_effect = [
            yes,
            [{"luma": 255}, {"luma": 85}],
            yes,
            yes,
            [{}, {"luma": 110}],
            yes,
        ]
        result = b.execute(self.conn, b.PHYSICAL, "cool")
        self.assertEqual(result["report"]["luma"], [85, 110])
        self.conn.listen.side_effect = [[{}, {"permitted": False}]]
        self.assertNotIn("luma", b.execute(self.conn, b.PHYSICAL, "dim")["report"])

    def test_physical_transport(self):
        sdk = Mock(Timeout=TimeoutError, ServiceError=PermissionError)
        connection = MagicMock()
        connection.__enter__.return_value = self.conn
        sdk.connect.return_value = connection
        self.conn.gesture.return_value = {"state": "over", "name": "nod"}
        request = dict(id="trial", version=1, kind=b.PHYSICAL, operation="nod")
        with (
            patch.dict("sys.modules", {"pai": sdk}),
            patch.dict("os.environ", self.env, clear=True),
            patch.object(b, "cli", return_value=self.info),
        ):
            self.assertEqual(b.rpc(request)["report"]["reading"], "motion")
            sdk.connect.assert_called_once_with(
                self.env["AUTONOMOUS_ADDRESS"], 8765, timeout=2
            )
            self.conn.server_info["sessionId"] = "changed"
            self.assertEqual(b.rpc(request)["report"]["status"], "disconnected")
            self.conn.gesture.assert_called_once()
            self.assertEqual(connection.__exit__.call_count, 2)

    def test_malformed(self):
        for op in ["shell", "body/mood", {"say": "hi", "extra": 1}]:
            with self.assertRaises(ValueError):
                b.rpc(dict(id="test", version=1, kind=b.SDK, operation=op))


if __name__ == "__main__":
    unittest.main()
