import json
import math
import time
from typing import Any, Coroutine
from pathlib import Path
import asyncio

from websockets.asyncio.client import connect
from websockets import ClientConnection
from websockets.exceptions import ConnectionClosedError

from file_sync_backend import AbstractFileSyncApi


def divmod_fi(a: float, b: int):
    return math.floor(a) // b, a % b


class XesCloudVarBackend(AbstractFileSyncApi):
    VarData = tuple[float, str]  # (time, message)

    async def _pre_refresh(self, t=time.time()):
        group, bias = divmod_fi(t, self.group_time)
        socket = await connect(
            "wss://api.xueersi.com/codecloudvariable/ws:80"
        ).__aenter__()
        await socket.send(
            json.dumps(
                {
                    "method": "handshake",
                    "user": self.uid,
                    "project_id": self.pid_prefix + str(group),
                }
            )
        )
        socket_prev = None
        if bias < self.check_prev_time:
            socket_prev = await connect(
                "wss://api.xueersi.com/codecloudvariable/ws:80"
            ).__aenter__()
            await socket_prev.send(
                json.dumps(
                    {
                        "method": "handshake",
                        "user": self.uid,
                        "project_id": self.pid_prefix + str(group),
                    }
                )
            )
        return (socket_prev, socket)

    def __init__(
        self, pid_prefix: str, check_prev_time: float, group_time: int, uid="1"
    ) -> None:
        super().__init__()
        self.check_prev_time = check_prev_time
        self.group_time = group_time
        self.uid = uid
        self.pid_prefix = pid_prefix
        self.time_last = time.time()
        self.clients: None | tuple[ClientConnection | None, ClientConnection] = None

    async def _refresh(self):
        if self.clients is None:
            print("首次刷新")
            self.clients = await self._pre_refresh(self.time_last)

        messages: set[str] = set()
        results: list[Coroutine[Any, Any, Any]] = []
        now = time.time()
        client: ClientConnection | None
        for client in self.clients:
            if client is None:
                continue
            while True:
                try:
                    async with asyncio.timeout(.05):
                        i = await client.recv()
                    print("[DEBUG]", str(i))
                    messages.add(str(i))
                except (ConnectionClosedError, TimeoutError, asyncio.TimeoutError):
                    break
                except asyncio.CancelledError:
                    break
            print("[DEBUG]", messages)
            await client.__aexit__(None, None, None)


        for s in messages:
            try:
                data: XesCloudVarBackend.VarData | Any = json.loads(s)
                t = data[0]
                msg = data[1]
                if (
                    isinstance(t, float)
                    and isinstance(msg, str)
                    and self.time_last <= t < now
                ):
                    assert msg[:2] == "\u2601 "
                    results.append(self._handle(msg[2:]))
            except Exception:
                print("消息格式错误：", s)

        self.time_last = now
        self.clients = await self._pre_refresh(self.time_last)

        for i in results:
            await i

    async def _send_raw(self, message: str):
        group, bias = divmod_fi(time.time(), self.group_time)
        socket = await connect(
            "wss://api.xueersi.com/codecloudvariable/ws:80"
        ).__aenter__()
        socket_prev = None
        if bias < self.check_prev_time:
            socket_prev = await connect(
                "wss://api.xueersi.com/codecloudvariable/ws:80"
            ).__aenter__()

        for c in (socket, socket_prev):
            if c is None:
                continue
            await c.send(
                json.dumps(
                    {
                        "project_id": self.pid_prefix + str(group),
                        "method": "create",
                        "value": "0",
                        "name": "\u2601 " + message,
                        "user": self.uid,
                    }
                )
            )
            await c.send(
                json.dumps(
                    {
                        "project_id": self.pid_prefix + str(group),
                        "method": "set",
                        "value": "1",
                        "name": "\u2601 " + message,
                        "user": self.uid,
                    }
                )
            )
            group -= 1


if __name__ == "__main__":

    async def main():
        api = XesCloudVarBackend(
            "adc107510ca7433099e1dec248a43604_",
            1.5,
            5,
            "a3a1d2f156fa4dd282e8dab22b994e99_",
        )
        path = Path(input("path: ")).expanduser().resolve()
        if not path.exists():
            print("path not exists")
            return
        elif not path.is_dir():
            print("expected directory")
            return
        print(str(path))

        is_sender = False
        if input("is sender(y/n)? ") == "y":
            is_sender = True
            sync = api.sender(path)
        else:
            sync = api.receiver(path)

        while True:
            t = time.time()
            await asyncio.sleep(5 - t % 5)
            await sync.refresh()
            if not is_sender:
                await sync.send_and_wait() # pyright: ignore[reportAttributeAccessIssue]

    asyncio.run(main())
