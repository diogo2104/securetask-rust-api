"""Check the Git index, not untracked files or the working tree.

Limited heuristic scan; never prints matched credential values.
"""
import pathlib
import re
import subprocess
import sys

MAX_BYTES = 1_048_576
KEY_NAMES = {'master.key', 'id_rsa', 'id_ed25519', 'id_ecdsa', 'id_dsa',
             '.netrc', '.pypirc', 'credentials.json'}
KEY_SUFFIXES = {'.pem', '.key', '.p8', '.p12', '.pfx', '.jks', '.keystore'}
PATTERNS = (
    re.compile(rb'(?m)^-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY-----\r?$'),
    re.compile(rb'\bgh[pousr]_[A-Za-z0-9]{36,}\b'),
    re.compile(rb'\bgithub_pat_[A-Za-z0-9_]{50,}\b'),
    re.compile(rb'\b(?:AKIA|ASIA)[A-Z0-9]{16}\b'),
    re.compile(rb'\bsk_live_[A-Za-z0-9]{16,}\b'),
    re.compile(rb'\bxox[baprs]-[A-Za-z0-9-]{20,}\b'),
)


def prohibited(path):
    name = pathlib.PurePosixPath(path).name.lower()
    env = name == '.env' or name.startswith('.env.')
    sample = name.endswith(('.example', '.sample', '.template'))
    return ((env and not sample) or name == '.envrc' or name.startswith('.envrc.')
            or name in KEY_NAMES or pathlib.PurePosixPath(name).suffix in KEY_SUFFIXES)


def git(*args, cwd=None):
    return subprocess.check_output(['git', *args], cwd=cwd)


def main():
    root = git('rev-parse', '--show-toplevel').decode().rstrip('\n')
    entries = git('ls-files', '--stage', '-z', cwd=root).split(b'\0')
    findings = []
    skipped = 0
    scanned = 0
    for entry in filter(None, entries):
        metadata, raw_path = entry.split(b'\t', 1)
        mode, oid, stage = metadata.decode('ascii').split()
        path = raw_path.decode('utf-8', errors='surrogateescape')
        if stage != '0':
            findings.append((path, 'unmerged index entry'))
            continue
        if prohibited(path):
            findings.append((path, 'sensitive filename'))
            continue
        if mode not in ('100644', '100755') or int(git('cat-file', '-s', oid, cwd=root)) > MAX_BYTES:
            skipped += 1
            continue
        data = git('cat-file', 'blob', oid, cwd=root)
        if b'\0' in data:
            skipped += 1
            continue
        scanned += 1
        if any(pattern.search(data) for pattern in PATTERNS):
            findings.append((path, 'possible credential pattern'))
    for path, reason in findings:
        print(f'{reason}: {path!r}')
    print(f'Guard: {len(findings)} finding(s); {scanned} text files scanned; {skipped} binary/large/special entries skipped.')
    print('Scope: staged Git index, selected patterns only; not an audit of history.')
    return int(bool(findings))


if __name__ == '__main__':
    sys.exit(main())
