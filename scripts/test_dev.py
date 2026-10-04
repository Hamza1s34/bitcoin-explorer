"""Check launcher cleanup with a fake Docker CLI; no real containers are created."""

import os
from pathlib import Path
import shutil
import signal
import subprocess
import tempfile
import time
import unittest

ROOT = Path(__file__).resolve().parents[1]
FAKE_DOCKER = '''#!/usr/bin/env python3
import os, sys, time
from pathlib import Path
args = sys.argv[1:]
with open(os.environ["DOCKER_TEST_LOG"], "a") as log:
    log.write(" ".join(args) + "\\n")
if args == ["info"]:
    sys.exit(int(os.environ.get("DOCKER_TEST_INFO_EXIT", "0")))
if args[:2] == ["compose", "up"]:
    Path(os.environ["DOCKER_TEST_READY"]).touch()
    if os.environ.get("DOCKER_TEST_WAIT"):
        try:
            time.sleep(30)
        except KeyboardInterrupt:
            sys.exit(0)
    sys.exit(int(os.environ.get("DOCKER_TEST_UP_EXIT", "0")))
'''


class LauncherTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)
        shutil.copy2(ROOT / "dev", self.directory / "dev")
        binary = self.directory / "bin"
        binary.mkdir()
        docker = binary / "docker"
        docker.write_text(FAKE_DOCKER)
        docker.chmod(0o755)
        self.log = self.directory / "calls.log"
        self.ready = self.directory / "started"
        self.env = {
            **os.environ,
            "PATH": f"{binary}:{os.environ['PATH']}",
            "DOCKER_TEST_LOG": str(self.log),
            "DOCKER_TEST_READY": str(self.ready),
        }

    def run_dev(self, *args):
        return subprocess.run(["./dev", *args], cwd=self.directory, env=self.env,
                              text=True, capture_output=True, timeout=10)

    def test_start_generates_private_password_and_stops_all_services(self):
        result = self.run_dev()
        self.assertEqual(result.returncode, 0, result.stderr)
        env_file = self.directory / ".env"
        self.assertEqual(env_file.stat().st_mode & 0o777, 0o600)
        self.assertRegex(env_file.read_text(), r"^POSTGRES_PASSWORD=[a-f0-9]{48}\n$")
        self.assertNotIn(env_file.read_text().strip(), result.stdout + result.stderr)
        calls = self.log.read_text().splitlines()
        self.assertIn("compose config --quiet", calls)
        self.assertIn("compose up --build --abort-on-container-exit", calls)
        self.assertEqual(calls[-1], "compose stop --timeout 10")

    def test_failed_up_preserves_exit_status_and_cleans_up(self):
        self.env["DOCKER_TEST_UP_EXIT"] = "7"
        self.assertEqual(self.run_dev().returncode, 7)
        self.assertEqual(self.log.read_text().splitlines()[-1], "compose stop --timeout 10")

    def test_stop_does_not_create_password_or_start_services(self):
        self.assertEqual(self.run_dev("stop").returncode, 0)
        self.assertFalse((self.directory / ".env").exists())
        self.assertNotIn("compose up", self.log.read_text())
        self.assertEqual(self.log.read_text().splitlines()[-1], "compose stop --timeout 10")

    def test_existing_configuration_is_preserved(self):
        env_file = self.directory / ".env"
        env_file.write_text("POSTGRES_PASSWORD=existing-local-value\n")
        self.assertEqual(self.run_dev().returncode, 0)
        self.assertEqual(env_file.read_text(), "POSTGRES_PASSWORD=existing-local-value\n")

    def test_daemon_failure_has_actionable_error(self):
        self.env["DOCKER_TEST_INFO_EXIT"] = "1"
        result = self.run_dev()
        self.assertEqual(result.returncode, 1)
        self.assertIn("Docker is not running", result.stderr)
        self.assertFalse((self.directory / ".env").exists())

    def test_interrupt_stops_stack(self):
        self.env["DOCKER_TEST_WAIT"] = "1"
        process = subprocess.Popen(["./dev"], cwd=self.directory, env=self.env,
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                   start_new_session=True)
        try:
            deadline = time.monotonic() + 5
            while not self.ready.exists() and time.monotonic() < deadline:
                time.sleep(0.02)
            self.assertTrue(self.ready.exists(), "Compose up did not start")
            os.killpg(process.pid, signal.SIGINT)
            process.communicate(timeout=5)
            self.assertIn(process.returncode, (0, 130))
            self.assertEqual(self.log.read_text().splitlines()[-1], "compose stop --timeout 10")
        finally:
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGKILL)
                process.communicate()


if __name__ == "__main__":
    unittest.main()

