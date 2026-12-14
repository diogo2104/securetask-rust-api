"""Regression tests use isolated repositories and synthetic markers only."""
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / 'scripts' / 'secret_guard.py'


class GuardTests(unittest.TestCase):
    def run_case(self, files, expected, *, unstaged=None, marker=None):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            subprocess.run(['git', 'init', '-q', tmp], check=True)
            for name, content in files.items():
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(content)
            subprocess.run(['git', 'add', '-f', '--all'], cwd=tmp, check=True)
            for name, content in (unstaged or {}).items():
                (root / name).write_bytes(content)
            result = subprocess.run([sys.executable, str(SCRIPT)], cwd=tmp,
                                    capture_output=True, text=True, check=False)
            self.assertEqual(result.returncode, expected, result.stderr + result.stdout)
            if marker is not None:
                self.assertNotIn(marker.decode(), result.stdout + result.stderr)
            return result.stdout

    def test_private_filenames(self):
        for name in ['.env', 'nested/.env.production', '.envrc', 'id_ed25519', 'keys/app.p12', 'credentials.json']:
            with self.subTest(name=name):
                self.run_case({name: b'example'}, 1)

    def test_templates_and_migrations(self):
        self.run_case({'.env.example': b'DB_PASSWORD=placeholder', 'db/migrate/001.sql': b'SELECT 1;',
                       'config/credentials.yml.enc': b'encrypted-demo'}, 0)

    def test_token_patterns(self):
        for token in [b'gh' + b'p_' + b'A' * 36, b'github_' + b'pat_' + b'B' * 50,
                      b'AK' + b'IA' + b'C' * 16, b'sk_' + b'live_' + b'D' * 20,
                      b'xox' + b'b-' + b'E' * 24, b'-----BEGIN ' + b'PRIVATE KEY-----']:
            with self.subTest(pattern=token[:4]):
                self.run_case({'config.txt': token + b'\n'}, 1, marker=token)

    def test_staged_content_not_worktree(self):
        token = b'gh' + b'p_' + b'F' * 36
        self.run_case({'config.txt': token}, 1, unstaged={'config.txt': b'fixed'}, marker=token)
        self.run_case({'config.txt': b'clean'}, 0, unstaged={'config.txt': token, '.env': b'private'})

    def test_template_does_not_exempt_content(self):
        self.run_case({'.env.example': b'gh' + b'p_' + b'G' * 36}, 1)

    def test_reports_skipped_files(self):
        output = self.run_case({'image.bin': b'\0abc', 'large.txt': b'a' * 1_048_577}, 0)
        self.assertIn('2 binary/large/special entries skipped', output)


if __name__ == '__main__':
    unittest.main()
