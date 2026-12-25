"""Compare one two-player challenge across a Rust client and a Rust or CE peer.

Use the first match in traces from the same fresh local server. The inputs
contain player identifiers. Only report aggregate results and state transitions.
"""

import argparse
from pathlib import Path
import re


def require(ok, message):
    if not ok:
        raise ValueError(message)


def rust_steps(log, graph):
    pattern = rf"^career graph {re.escape(graph)} @(\d+): enter (\w+)"
    return [(int(tick), state) for tick, state in re.findall(pattern, log, re.M)]


def ce_steps(log):
    # The Rust trace starts at one, the CE challenge host at zero.
    pattern = r"ONLINE_CHALLENGE @(\d+) STATE \S+ -> (\w+)"
    return [(int(tick) + 1, state) for tick, state in re.findall(pattern, log)]


def results(log):
    final = re.search(r"^online: final results: (.+)$", log, re.M)
    require(final and "online: challenge complete:" in log, "missing local completion or results")
    rows = re.findall(r"user_id: (\d+), result: GameResult \{ ([^}]+) \}", final[1])
    require(len(rows) == 2 and rows[0][0] != rows[1][0], "expected two different players")
    return {int(player): dict(field.split(": ", 1) for field in row.split(", ")) for player, row in rows}


def check_look(log):
    if "ONLINE look of " in log:
        require("ONLINE look for puppet 0 built:" in log and "not in the Skate 2 data" not in log
                and "refused" not in log, "CE skipped or rejected remote models")
    else:
        require("character built in " in log and "character failed:" not in log
                and "shows as the default skater" not in log, "Rust missing or fallback character")


def check_free(log):
    if "ONLINE remote " in log:
        samples = set(re.findall(r"ONLINE remote .+? on puppet 0: hips ([^\n]+)", log))
        require(len(samples) >= 2, "missing CE remote movement")
    else:
        require(re.search(r"^online: \w+ shows$", log, re.M)
                and "ticks at or past the newest sample" in log, "missing Rust remote playback")


def compare(server, rust, peer, graph, require_looks=False):
    slots = re.findall(r"^(\S+) joined game (\d+) in slot ([01])", server, re.M)
    require(len(slots) == 2 and slots[0][1] == slots[1][1] and [s[2] for s in slots] == ["0", "1"],
            "expected one host and one guest in the same game")
    game = slots[0][1]
    require("skater restore palette:" not in rust + peer, "remote skinning failed during playback")
    if require_looks:
        check_look(rust)
        check_look(peer)
    if graph == "freeskate":
        require(f"game {game} created: type 8 " in server and f"left game {game}" not in server,
                "not a connected Free Skate session")
        check_free(rust)
        check_free(peer)
        return "Free Skate / two connected players / both clients playing remote samples"
    before, marker, _ = server.partition(f"game {game}: results")
    require(marker and re.search(rf"game {game}: challenge \d+ started", before), "no finished server round")
    require(f"left game {game}" not in before, "player left before results")
    # CE's auto-start can begin the next game while the harness flushes
    # the first scoreboard. Bound each trace by its own first result table.
    a = rust_steps(rust.partition("online: final results:")[0], graph)
    ce = "ONLINE_CHALLENGE" in peer
    b = (ce_steps(peer.partition("ONLINE_CHALLENGE final results:")[0]) if ce
         else rust_steps(peer.partition("online: final results:")[0], graph))
    require(a and b and a[-1][1] == b[-1][1] == "complete", "both graphs must finish")
    require(not any("disconnect" in state for _, state in a + b), "disconnect path")
    for i, (left, right) in enumerate(zip(a, b)):
        require(left == right, f"transition {i + 1} differs: {left} vs {right}")
    require(len(a) == len(b), "different transition counts")
    rows = results(rust)
    names = {name: int(uid, 16) for name, uid in
             re.findall(r"signed in as (\S+) \(([a-fA-F0-9]+),", server)}
    require({names.get(slot[0]) for slot in slots} == rows.keys(), "results do not belong to both players")
    require(all("ranking" in row and "score" in row for row in rows.values()), "incomplete result row")
    if ce:
        line = re.search(r"ONLINE_CHALLENGE final results: (.+)", peer)
        require(line, "missing CE results")
        other = {names.get(name): (rank, score) for rank, name, score in
                 re.findall(r"\[(\d+)\. (\S+) (-?\d+)\]", line[1])}
        require(other == {uid: (r["ranking"], r["score"]) for uid, r in rows.items()},
                "CE and Rust rankings or scores differ")
    else:
        require(rows == results(peer), "Rust result tables differ")
    scores = sorted((int(row["ranking"]), int(row["score"])) for row in rows.values())
    return f"{graph} / {len(a)} matching transitions / {a[-1][0]} ticks / rank and score {scores}"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--require-looks", action="store_true", help="fail on default or missing remote models")
    parser.add_argument("graph", help="challenge graph name or freeskate")
    for key in ("server", "rust", "peer"):
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    try:
        logs = [p.read_text(encoding="utf-8", errors="replace") for p in (args.server, args.rust, args.peer)]
        print(compare(*logs, args.graph, args.require_looks))
    except ValueError as error:
        parser.exit(1, f"Check failed: {error}\n")
