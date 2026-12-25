"""Offline fixtures for the mixed-client log checker."""

import unittest

from check_online_round import compare


SERVER = """signed in as Host (a, local)
signed in as Guest (b, local)
game 1 created: type 0 challenge 5
Host joined game 1 in slot 0
Guest joined game 1 in slot 1
game 1: challenge 5 started
game 1: results
"""
RUST = """career graph demo @1: enter initial
career graph demo @61: enter complete
online: challenge complete: GameResult
online: final results: [PlayerStats { user_id: 10, result: GameResult { ranking: 1, score: 30 } }, PlayerStats { user_id: 11, result: GameResult { ranking: 2, score: 2 } }]
"""
CE = """[0] ONLINE_CHALLENGE @0 STATE none -> initial
[60] ONLINE_CHALLENGE @60 STATE initial -> complete
ONLINE_CHALLENGE final results: [1. Host 30] [2. Guest 2]
"""


class RoundComparison(unittest.TestCase):
    def test_both_formats(self):
        for peer in (CE, RUST):
            self.assertIn("2 matching transitions", compare(SERVER, RUST, peer, "demo"))

    def test_auto_started_rematch(self):
        self.assertIn("2 matching transitions", compare(SERVER, RUST + RUST, CE + CE, "demo"))

    def test_invalid_rounds(self):
        for peer in (RUST + "online: skater restore palette: invalid character skinning graph",
                     CE.replace("@60", "@59"), CE.replace("Host 30", "Host 31"),
                     CE.replace("Guest", "Host"), CE.split("final results")[0],
                     RUST.replace("11,", "10,"), RUST.replace("score: 2", "score: 3"),
                     RUST.replace("initial", "disconnected")):
            with self.subTest(peer=peer), self.assertRaises(ValueError):
                compare(SERVER, RUST, peer, "demo")
        for server in (SERVER.replace("slot 1", "slot 0"), SERVER.replace("results", "loading"),
                       SERVER.replace("started", "started\nHost left game 1")):
            with self.subTest(server=server), self.assertRaises(ValueError):
                compare(server, RUST, CE, "demo")

    def test_free_skate_requires_remote_playback(self):
        server = SERVER.split("game 1: challenge")[0].replace("type 0", "type 8")
        rust = "online: abc shows\nonline: abc: 34 of 600 ticks at or past the newest sample"
        ce = "ONLINE remote Host on puppet 0: hips 1 2 3\nONLINE remote Host on puppet 0: hips 3 2 1"
        self.assertIn("Free Skate", compare(server, rust, ce, "freeskate"))
        with self.assertRaises(ValueError):
            compare(server, rust, ce.replace("3 2 1", "1 2 3"), "freeskate")
        with self.assertRaises(ValueError):
            compare(server, rust, ce, "freeskate", require_looks=True)


if __name__ == "__main__":
    unittest.main()
