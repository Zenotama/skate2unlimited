"""Run a compiled Cargo build script with disposable inputs, outside its real OUT_DIR."""

import os
from pathlib import Path
import secrets
import subprocess
import sys
import tempfile


def check(script):
    with tempfile.TemporaryDirectory() as scratch:
        root = Path(scratch)
        credential = root / "online key.txt"
        generated = root / "online-build.bin"
        online, other, updater = (secrets.token_hex(32) for _ in range(3))

        def run(key=None, update=None, version="1.0.0", reject=False):
            env = {k: v for k, v in os.environ.items() if not k.startswith("SKATE2_")}
            env.update(OUT_DIR=scratch, CARGO_PKG_VERSION=version)
            generated.unlink(missing_ok=True)
            if key is not None:
                env["SKATE2_ONLINE_KEY_FILE"] = str(credential)
                credential.write_text(key + "\n", encoding="ascii")
            if update is not None:
                env["SKATE2_RELEASE_SECRET"] = update
            result = subprocess.run([script], cwd=root, env=env, capture_output=True)
            output = result.stdout + result.stderr
            for value in (key, update):
                if value and value.encode() in output:
                    raise AssertionError("build script printed a credential")
            if reject:
                assert result.returncode and not generated.exists()
                return
            assert result.returncode == 0
            identity = generated.read_bytes()
            assert len(identity) == 32 and identity.hex().encode() not in output
            public = [line for line in result.stdout.splitlines() if b"rustc-env=SKATE2_UPDATE_PUBLIC_KEY=" in line]
            assert len(public) == int(update is not None)
            return identity, public

        first, _ = run(online)
        second, trust = run(online.upper(), updater, version="2.0.0")
        assert first == second
        third, unchanged = run(other, updater)
        assert third != first and unchanged == trust
        assert run(update=updater)[0] != run(update=updater)[0]
        assert run()[0] != first
        run("invalid", updater, reject=True)
        run(online, "invalid", reject=True)
        run(online, online.upper(), reject=True)
        print("Passed multiplayer and update credential isolation checks")


if __name__ == "__main__":
    check(Path(sys.argv[1]).resolve(strict=True))
