"""Started by the core. Prints one JSON line with its port, and exits when the core does."""

from __future__ import annotations

import json
import logging
import os
import socket
import sys
import threading
from pathlib import Path

import uvicorn

from .macos_say import MacosSay
from .providers import ProviderError
from .server import create_app
from .whisper_local import WhisperLocal

DEFAULT_MODEL = Path(__file__).resolve().parents[3] / "models" / "ggml-small-q5_1.bin"


def exit_with_parent() -> None:
    """The core holds our stdin open. When it closes, for any reason, we leave."""
    sys.stdin.buffer.read()
    os._exit(0)


def announce(**fields: object) -> None:
    print(json.dumps(fields), flush=True)


def main() -> int:
    logging.basicConfig(level=logging.WARNING, stream=sys.stderr)
    token = os.environ.pop("BOLO_GATEWAY_TOKEN", "")
    if not token:
        announce(error="BOLO_GATEWAY_TOKEN is not set")
        return 2
    threading.Thread(target=exit_with_parent, daemon=True).start()
    try:
        stt = WhisperLocal(Path(os.environ.get("BOLO_STT_MODEL", DEFAULT_MODEL)))
    except ProviderError as e:
        announce(error=str(e))
        return 3
    with socket.create_server(("127.0.0.1", 0)) as listener:
        app = create_app(stt, MacosSay(), token)
        # No access log: nothing about a session belongs in ordinary logs.
        config = uvicorn.Config(app, log_level="warning", access_log=False, ws="websockets")
        announce(port=listener.getsockname()[1])
        uvicorn.Server(config).run(sockets=[listener])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
