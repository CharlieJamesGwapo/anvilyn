"""Never query a child-owned output cursor while enforcing capture bounds."""
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parents[1]
if str(SCRIPTS) not in sys.path:
    sys.path.insert(0, str(SCRIPTS))
import native_validation as native
import release

class NoCursor:
    def __init__(self, inner): self.inner = inner
    def __getattr__(self, name): return getattr(self.inner, name)
    def __enter__(self): self.inner.__enter__(); return self
    def __exit__(self, *args): return self.inner.__exit__(*args)
    def tell(self): raise AssertionError("shared child output cursor queried")

class CaptureObservationTests(unittest.TestCase):
    def test_metadata_capture_never_queries_shared_cursor(self):
        factory = tempfile.TemporaryFile
        with tempfile.TemporaryDirectory() as directory, patch.object(tempfile, 'TemporaryFile', side_effect=lambda *a, **kw: NoCursor(factory(*a, **kw))):
            value = release._run_metadata([sys.executable, '-c', "import time;time.sleep(0.05);print(123)"], Path(directory))
        self.assertEqual(value.strip(), b'123')

    def test_executable_captures_never_query_shared_cursor(self):
        factory = Path.open
        def opened(path, *a, **kw):
            stream = factory(path, *a, **kw)
            return NoCursor(stream) if a and a[0] == 'wb' else stream
        with tempfile.TemporaryDirectory() as directory, patch.object(Path, 'open', opened):
            root = Path(directory).resolve(); logs = root / 'logs'; logs.mkdir(); commands = []
            args = ['-c', "import time;time.sleep(0.05);print(123)"]
            self.assertEqual(release._smoke_command(sys.executable, args, root, dict(os.environ), logs).strip(), b'123')
            self.assertEqual(native._execute(sys.executable, args, root, dict(os.environ), logs, 'native', commands).strip(), b'123')
            self.assertEqual(commands[0]['exit_code'], 0)

    def test_size_observation_preserves_cursor_and_rejects_overflow(self):
        with tempfile.TemporaryFile() as stream:
            stream.write(b'12345'); stream.flush(); stream.seek(2)
            self.assertEqual(release._capture_size(stream), 5)
            self.assertEqual(stream.tell(), 2)
        with tempfile.TemporaryDirectory() as directory, patch.object(release, 'MAX_DOCUMENT_BYTES', 32):
            with self.assertRaises(release.ReleaseError):
                release._run_metadata([sys.executable, '-c', "print('x'*100)"], Path(directory))
