"""Location of the separate game metadata repository."""
import os
from pathlib import Path


def sdk_repository(root):
    configured = os.environ.get('PG3D_SDK_REPO')
    if not configured:
        return root.parent / 'PG3D-SDK'
    path = Path(configured).expanduser()
    return path if path.is_absolute() else root / path
