import os
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
from sdk_tools.paths import sdk_repository


class SdkPathTests(unittest.TestCase):
    def test_default_checkout_is_a_sibling(self):
        with patch.dict(os.environ, {}, clear=True):
            self.assertEqual(sdk_repository(Path('/projects/client')), Path('/projects/PG3D-SDK'))

    def test_explicit_absolute_checkout(self):
        with patch.dict(os.environ, {'PG3D_SDK_REPO': '/metadata/sdk'}):
            self.assertEqual(sdk_repository(Path('/projects/client')), Path('/metadata/sdk'))

    def test_relative_override_is_resolved_against_project_root(self):
        with patch.dict(os.environ, {'PG3D_SDK_REPO': 'local/sdk'}):
            self.assertEqual(sdk_repository(Path('/projects/client')), Path('/projects/client/local/sdk'))


if __name__ == '__main__':
    unittest.main()
