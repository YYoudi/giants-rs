import hashlib
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from tools import audit_source_tree as audit


class SourceTreeAuditTests(unittest.TestCase):
    def fixture(self, object_format='sha1'):
        temporary = tempfile.TemporaryDirectory(prefix='source-audit-')
        root = Path(temporary.name).resolve()
        assert root.parent == Path(tempfile.gettempdir()).resolve()
        assert root.name.startswith('source-audit-')
        self.addCleanup(temporary.cleanup)

        def git(*args, data=None):
            return subprocess.check_output(['git', '-C', str(root), *args], input=data)

        try:
            git('init', '-q', '--object-format='+object_format)
        except subprocess.CalledProcessError:
            if object_format == 'sha256':
                self.skipTest('Git does not support SHA256 repositories')
            raise
        git('config', 'user.name', 'Audit Test')
        git('config', 'user.email', 'audit@example.invalid')
        git('config', 'core.autocrlf', 'false')
        for directory in ['one', 'two']:
            (root/directory).mkdir()
            (root/directory/'space name é.txt').write_bytes(b'shared subtree\n')
        image = b'RIFF'+b'\0'*4+b'WEBP'+b'\0synthetic test image'
        digest = hashlib.sha256(image).hexdigest()
        allowed = 'docs/gallery/media/'+digest+'.webp'
        (root/allowed).parent.mkdir(parents=True)
        (root/allowed).write_bytes(image)
        git('add', '-A')
        git('commit', '-qm', 'initial paths')
        git('branch', 'retained-history')
        git('mv', 'one', 'renamed')
        (root/'historic-alias.webp').write_bytes(image)
        (root/'labels.md').write_bytes(b'FUN_'+b'00000000\n')
        git('add', '-A')
        git('commit', '-qm', 'renamed and aliased paths')
        parent = git('rev-parse', 'HEAD').decode().strip()
        link_blob = git('hash-object', '-w', '--stdin', data=b'renamed/space name').decode().strip()
        git('update-index', '--add', '--cacheinfo', '120000,'+link_blob+',shortcut')
        git('update-index', '--add', '--cacheinfo', '160000,'+parent+',module')
        git('commit', '-qm', 'link leaves')
        side_blob = git('hash-object', '-w', '--stdin', data=b'other reachable branch').decode().strip()
        side_tree = git('mktree', data=('100644 blob '+side_blob+'\tbranch-only.txt\n').encode()).decode().strip()
        side_commit = git('commit-tree', side_tree, '-p', parent, data=b'other branch\n').decode().strip()
        git('update-ref', 'refs/heads/other-lane', side_commit)
        return root, git, {allowed: digest}

    def assert_matches_recursive_git_inventory(self, object_format):
        root, git, approved = self.fixture(object_format)
        expected_commits = git('rev-list', '--all').decode().splitlines()
        expected_blobs, expected_restricted = {}, set()
        # Independent Git CLI oracle: the original exhaustive inventory.
        for commit in expected_commits:
            for row in git('ls-tree', '-rz', commit).split(b'\0'):
                if not row:
                    continue
                fields, raw_path = row.split(b'\t', 1)
                mode, kind, identity = fields.decode().split()
                path = raw_path.decode('utf8')
                if (Path(path).suffix.lower() in audit.RESTRICTED and path not in approved) or mode in ('120000', '160000'):
                    expected_restricted.add(path)
                if kind == 'blob':
                    expected_blobs.setdefault(identity, set()).add(path)
        commits, blobs, restricted = audit.reachable_paths(root, approved)
        self.assertEqual(set(commits), set(expected_commits))
        self.assertEqual(len(commits), len(expected_commits))
        self.assertEqual(blobs, expected_blobs)
        self.assertEqual(restricted, expected_restricted)
        all_paths = set().union(*blobs.values())
        self.assertIn('one/space name é.txt', all_paths)
        self.assertIn('two/space name é.txt', all_paths)
        self.assertIn('renamed/space name é.txt', all_paths)
        self.assertIn('branch-only.txt', all_paths)
        self.assertIn('module', restricted)
        self.assertIn('shortcut', restricted)

    def test_shared_trees_keep_every_historical_prefix_and_link_leaf(self):
        self.assert_matches_recursive_git_inventory('sha1')

    def test_sha256_tree_object_ids_keep_the_same_inventory(self):
        self.assert_matches_recursive_git_inventory('sha256')

    def test_approved_image_does_not_clear_an_unapproved_historical_alias(self):
        root, _, approved = self.fixture()
        with patch.object(audit, 'approved_images', return_value=approved):
            result = audit.scan(root)
        restricted = {x['path'] for x in result['findings'] if x['flags'] == ['restricted_path_or_link']}
        self.assertEqual(restricted, {'historic-alias.webp', 'module', 'shortcut'})
        image = next(x for x in result['findings'] if 'approved_image_hash_or_format_mismatch' in x['flags'])
        self.assertIn('binary_nul', image['flags'])
        label = next(x for x in result['findings'] if x['path'] == 'labels.md')
        self.assertEqual(label['flags'], ['decompiler_label'])


if __name__ == '__main__':
    unittest.main()
