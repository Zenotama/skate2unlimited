"""Compare one challenge across two or three Rust or CE clients (Rust first).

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


def results(log, count):
    final = re.search(r"^online: final results: (.+)$", log, re.M)
    require(final and "online: challenge complete:" in log, "missing local completion or results")
    rows = re.findall(r"user_id: (\d+), result: GameResult \{ ([^}]+) \}", final[1])
    require(len(rows) == count == len({uid for uid, _ in rows}), "expected one result per player")
    return {int(player): dict(field.split(": ", 1) for field in row.split(", ")) for player, row in rows}


def check_look(log, count):
    if "ONLINE look of " in log:
        require(all(f"ONLINE look for puppet {i} built:" in log for i in range(count - 1))
                and "not in the Skate 2 data" not in log
                and "refused" not in log, "CE skipped or rejected remote models")
    else:
        built = set(re.findall(r"^online: (\w+)'s character built in ", log, re.M))
        require(len(built) >= count - 1 and "character failed:" not in log
                and "shows as the default skater" not in log, "Rust missing or fallback character")


def check_free(log):
    if "ONLINE remote " in log:
        samples = set(re.findall(r"ONLINE remote .+? on puppet 0: hips ([^\n]+)", log))
        require(len(samples) >= 2, "missing CE remote movement")
    else:
        require(re.search(r"^online: \w+ shows$", log, re.M)
                and "ticks at or past the newest sample" in log, "missing Rust remote playback")


def votes(log):
    return re.findall(r"^online: tick (\d+): player (\d+) votes (\d+)",
                      log.partition("online: final results:")[0], re.M)


def first_round(server):
    result = re.search(r"^game (\d+): results$", server, re.M)
    if not result:
        return server, None, ""
    return server[:result.start()], result[1], server[result.end():]


def check_rejoins(server, logs, returning):
    """After results the host drops and returns, then the last guest does the same."""
    before, marker, tail = first_round(server)
    slots = re.findall(r"^(\S+) joined game (\d+) in slot (\d+)", before, re.M)
    require(marker and len(returning) == 2 and len(slots) == len(logs) == 3,
            "recovery needs a finished three-player round")
    host, game, _ = slots[0]
    successor, guest = slots[1][0], slots[2][0]
    events = [f"{host} left game {game} ", f"game {game}'s host is now {successor}",
              f"{host} joined game {game} in slot 0", f"{guest} left game {game} ",
              f"{guest} joined game {game} in slot 2"]
    actual = [line for line in tail.splitlines()
              if " joined game " in line or " left game " in line or "'s host is now " in line]
    require(len(actual) == len(events) and all(
        a.startswith(e) if " left game " in e else a == e for a, e in zip(actual, events)),
            "unexpected leave, host migration or rejoin sequence")
    notices = (f"online: {successor} is the host", f"ONLINE log: {successor} is now the host")
    require(sum(any(msg in log for msg in notices) for log in logs) == 2,
            "both survivors must see the new host")
    for log, slot in zip(returning, (0, 2)):
        # A reconnect may assign a different ID to a returning guest.
        if slot == 0:
            log = log.partition(f"online: {guest} left (")[0].partition(f"ONLINE log: {guest} lost connection.")[0]
        if "ONLINE joined game" in log:
            joined = re.search(rf"ONLINE joined game {game} .* in slot {slot} with 2 other player", log)
            remotes = set(re.findall(r"ONLINE remote .+? on puppet (\d+): hips", log))
        else:
            joined = re.search(rf"online: joined game {game} in slot {slot}: .* 3 players, LobbySkate", log)
            remotes = set(re.findall(r"^online: (\w+) shows$", log, re.M))
        require(joined and len(remotes) == 2, f"slot {slot} did not return with both peers visible")


def compare(server, rust, peer, graph, require_looks=False, third=None):
    logs = [rust, peer] if third is None else [rust, peer, third]
    count = len(logs)
    before, marker, _ = first_round(server)
    slots = re.findall(r"^(\S+) joined game (\d+) in slot (\d+)", before, re.M)
    require(len(slots) == count and len({s[1] for s in slots}) == 1
            and [int(s[2]) for s in slots] == list(range(count)), "unexpected lobby roster")
    game = slots[0][1]
    for log in logs:
        require("skater restore palette:" not in log, "remote skinning failed during playback")
        if require_looks:
            check_look(log, count)
    if graph == "freeskate":
        require(count == 2, "Free Skate comparison needs two clients")
        require(f"game {game} created: type 8 " in server and f"left game {game}" not in server,
                "not a connected Free Skate session")
        check_free(rust)
        check_free(peer)
        return "Free Skate / two connected players / both clients playing remote samples"
    require(marker == game and re.search(rf"game {game}: challenge \d+ started", before),
            "no finished server round")
    require(f"left game {game}" not in before, "player left before results")
    # CE's auto-start can begin the next game while the harness flushes
    # the first scoreboard. Bound each trace by its own first result table.
    a = rust_steps(rust.partition("online: final results:")[0], graph)
    rows = results(rust, count)
    names = {name: int(uid, 16) for name, uid in
             re.findall(r"signed in as (\S+) \(([a-fA-F0-9]+),", before)}
    require({names.get(slot[0]) for slot in slots} == rows.keys(), "results do not belong to all players")
    require(all("ranking" in row and "score" in row for row in rows.values()), "incomplete result row")
    for peer in logs[1:]:
        ce = "ONLINE_CHALLENGE" in peer
        b = (ce_steps(peer.partition("ONLINE_CHALLENGE final results:")[0]) if ce
             else rust_steps(peer.partition("online: final results:")[0], graph))
        require(a and b and a[-1][1] == b[-1][1] == "complete", "all graphs must finish")
        require(not any("disconnect" in state for _, state in a + b), "disconnect path")
        for i, (left, right) in enumerate(zip(a, b)):
            require(left == right, f"transition {i + 1} differs: {left} vs {right}")
        require(len(a) == len(b), "different transition counts")
        if ce:
            line = re.search(r"ONLINE_CHALLENGE final results: (.+)", peer)
            require(line, "missing CE results")
            other = {names.get(name): (rank, score) for rank, name, score in
                     re.findall(r"\[(\d+)\. (\S+) (-?\d+)\]", line[1])}
            require(other == {uid: (r["ranking"], r["score"]) for uid, r in rows.items()},
                    "CE and Rust rankings or scores differ")
        else:
            require(rows == results(peer, count), "Rust result tables differ")
            require(votes(rust) == votes(peer), "Rust vote streams differ")
    scores = sorted((int(row["ranking"]), int(row["score"])) for row in rows.values())
    return f"{graph} / {len(a)} matching transitions / {a[-1][0]} ticks / rank and score {scores}"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--require-looks", action="store_true", help="fail on default or missing remote models")
    parser.add_argument("graph", help="challenge graph name or freeskate")
    for key in ("server", "rust", "peer"):
        parser.add_argument(key, type=Path)
    parser.add_argument("third", type=Path, nargs="?", help="optional third challenge trace")
    parser.add_argument("--rejoins", type=Path, nargs=2, metavar=("HOST", "GUEST"),
                        help="check post-match host migration and the first and last players' reconnect traces")
    args = parser.parse_args()
    try:
        logs = [p.read_text(encoding="utf-8", errors="replace") for p in (args.server, args.rust, args.peer)]
        third = args.third.read_text(encoding="utf-8", errors="replace") if args.third else None
        summary = compare(*logs, args.graph, args.require_looks, third)
        if args.rejoins:
            require(third is not None, "supply all three clients before --rejoins")
            returning = [p.read_text(encoding="utf-8", errors="replace") for p in args.rejoins]
            check_rejoins(logs[0], logs[1:] + [third], returning)
            if args.require_looks:
                for log in returning:
                    check_look(log, 3)
            summary += " / host migrated and both clients returned"
        print(summary)
    except ValueError as error:
        parser.exit(1, f"Check failed: {error}\n")
