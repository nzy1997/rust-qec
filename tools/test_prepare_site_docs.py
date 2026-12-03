"""Canonical contracts must refresh on every build, without modifying their source."""
from pathlib import Path
import json
import tempfile
import unittest
from tools.prepare_site_docs import SUPPORT_ARTIFACTS, prepare


class PrepareSiteDocsTests(unittest.TestCase):
    def test_stages_and_refreshes_both_contracts(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'site').mkdir()
            (root / 'site/versions.json').write_text(json.dumps({
                'default': 'master', 'versions': [
                    {'id': 'master', 'label': 'RustQEC 0.3 · Development', 'ref': 'master', 'path': '',
                     'channel': 'development', 'release_line': '0.3', 'native_release': '0.3.0'}
                ]
            }))
            members = []
            for name in ('qec-ilp-core', 'qec-code', 'rbposd', 'rilpqec', 'rmatching',
                         'rsinter', 'rstim'):
                members.append(name)
                manifest = root / name / 'Cargo.toml'
                manifest.parent.mkdir(parents=True)
                manifest.write_text(f'[package]\nname = "{name}"\nversion = "0.3.1"\n')
            (root / 'Cargo.toml').write_text('[workspace]\nmembers = [' +
                                             ','.join(f'"{name}"' for name in members) + ']\n')
            pairs = [('rstim/doc/QP101-ZY.md', 'qp101-protocol.md'),
                     ('docs/support-compatibility.md', 'support-compatibility.md'),
                     ('docs/maintainer-reference.md', 'maintainer-reference.md'),
                     ('docs/specs/loss-visible-circuit-subset-v1.md', 'loss-visible-circuit-subset-v1.md'),
                     ('rstim/doc/decoder-dataset.md', 'decoder-dataset.md'),
                     ('rstim/doc/rsmp-v1.md', 'rsmp-v1.md'),
                     ('rstim/doc/qasm2.md', 'qasm2.md'),
                     ('qec-code/doc/distance_benchmark.md', 'css-distance-benchmark.md')]
            for source, _ in pairs:
                path = root / source
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text('# Original\nUnicode: €\n## Mid-SWAP configuration migration\nMigration body\n')
            for filename in SUPPORT_ARTIFACTS:
                (root / 'docs' / filename).write_text('original support metadata\n')
            prepare(root)
            self.assertEqual((root / 'site/generated/support-core.md').read_text(), '# Original\nUnicode: €\n')
            self.assertEqual((root / 'site/generated/version-migration.md').read_text(), '## Mid-SWAP configuration migration\nMigration body\n')
            version = json.loads((root / 'site/generated/docs-version.json').read_text())
            self.assertEqual(version['id'], 'master')
            self.assertEqual(version['release_line'], '0.3')
            self.assertEqual(version['packages']['rstim']['version'], '0.3.1')
            for filename in SUPPORT_ARTIFACTS:
                self.assertEqual((root / 'site/static/support' / filename).read_bytes(),
                                 (root / 'docs' / filename).read_bytes())
                (root / 'docs' / filename).write_text('updated support metadata\n')
            for source, target in pairs:
                self.assertEqual((root / source).read_bytes(), (root / 'site/generated' / target).read_bytes())
                (root / source).write_text('# Revised\n## Mid-SWAP configuration migration\nNew migration\n')
            prepare(root)
            for filename in SUPPORT_ARTIFACTS:
                self.assertEqual((root / 'site/static/support' / filename).read_text(),
                                 'updated support metadata\n')
                self.assertEqual((root / 'docs' / filename).read_text(),
                                 'updated support metadata\n')
            for source, target in pairs:
                self.assertEqual((root / 'site/generated' / target).read_text(), '# Revised\n## Mid-SWAP configuration migration\nNew migration\n')
                self.assertEqual((root / source).read_text(), '# Revised\n## Mid-SWAP configuration migration\nNew migration\n')

    def test_missing_contract_fails_build(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(FileNotFoundError):
                prepare(Path(tmp))
