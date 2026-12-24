"""从发行包取出程序，检查 Win顺 的 JSON-RPC 消息。永不执行返回的动作。"""
import argparse
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]


def rpc(exe, messages):
    requests = [{"jsonrpc": "2.0", "id": i, "method": method, "params": params}
                for i, (method, params) in enumerate(messages, start=1)]
    payload = "".join(json.dumps(req, ensure_ascii=False) + "\n" for req in requests)
    run = subprocess.run([exe], input=payload.encode(), cwd=exe.parent,
                         capture_output=True, timeout=20, check=True)
    replies = [json.loads(line) for line in run.stdout.splitlines()]
    assert [r["id"] for r in replies] == [r["id"] for r in requests]
    assert not run.stderr and all(r["jsonrpc"] == "2.0" for r in replies)
    return [r["result"] for r in replies]


def file_action(command, path):
    return ("action", {"command": command, "action": "files", "trigger": "files",
                       "files": [str(path)], "item": {}, "text": ""})


def check_icons(archive, manifest):
    icon = manifest["icon"]
    assert icon == "tessoa.png"
    # Win顺 在深色背景下自动加载同目录的 .dark.png。
    normal = archive.read(icon)
    dark = archive.read(Path(icon).with_suffix(".dark.png").name)
    assert normal != dark
    assert all(data.startswith(b"\x89PNG\r\n\x1a\n") for data in (normal, dark))
    for command in manifest["commands"]:
        if "keyword" in command:
            assert command.get("icon", icon) == icon
        else:
            # Win顺 0.99.24 的文件右键菜单只支持内置符号。
            assert command["icon"].startswith(("ph:", "ph-fill:"))


def check(folder, live):
    manifest = json.loads((ROOT / "plugin.json").read_bytes())
    package = ROOT / "dist" / f"{manifest['id']}-{manifest['version']}.wsplugin"
    exe = folder / "winshun-tessoa.exe"
    with ZipFile(package) as archive:
        assert json.loads(archive.read("plugin.json")) == manifest
        assert manifest["runtime"]["program"] == exe.name
        check_icons(archive, manifest)
        exe.write_bytes(archive.read(exe.name))

    start = ("initialize", {"protocolVersion": "1", "locale": "zh", "settings": {}})
    end = ("shutdown", {})
    target = folder / "文件 夹 & 测试"
    target.mkdir()
    doc = target / "内容.txt"
    doc.touch()
    init, tabs, pasted, bad, setup, done = rpc(exe, [
        start,
        ("query", {"command": "tabs", "text": "", "limit": 100}),
        ("query", {"command": "tabs", "text": f'"{doc}"', "limit": 1}),
        file_action("open", r"relative\path"),
        ("query", {"command": "setup", "text": ""}), end])
    assert init["protocolVersion"] == "1" and not done
    assert pasted["items"][0]["data"]["path"] == str(doc)
    assert bad["effects"][0]["type"] == "notify"
    assert tabs["items"] and setup["items"]
    for result in (tabs, pasted, setup):
        for item in result["items"]:
            assert item.get("icon", manifest["icon"]) == manifest["icon"]
    if not live:
        print("Package, JSON-RPC, Unicode paths and invalid input OK")
        return

    row = next(item for item in tabs["items"] if "data" in item)
    data = row["data"]
    assert len(setup["items"]) == 2
    assert setup["items"][0]["copy"].endswith(" --open-window={path}")
    assert setup["items"][1]["copy"].endswith(" --reveal-window={path}")
    _, switch, copy, opened, located, here, setup_copy, _ = rpc(exe, [
        start,
        ("action", {"command": "tabs", "action": "switch", "item": row}),
        ("action", {"command": "tabs", "action": "copy", "item": row}),
        file_action("open", target), file_action("reveal", doc), file_action("reveal_here", doc),
        ("action", {"command": "setup", "action": "copy", "item": setup["items"][1]}), end])
    expected = f' --in-tab={data["window"]}:{data["tab"]}'
    assert switch["effects"][0]["args"].endswith(expected)
    assert copy["effects"][0] == {"type": "copy", "text": data["path"]}
    assert opened["effects"][0]["args"] == f'"--open-window={target}"'
    assert located["effects"][0]["args"] == f'"--reveal-window={doc}"'
    assert here["effects"][0]["args"].startswith(f'"--reveal-window={doc}" --in-tab=')
    assert setup_copy["effects"][0]["text"] == setup["items"][1]["copy"]
    print(f'{len(tabs["items"])} tabs. Switching, copying, open/reveal and setup effects OK')


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--live", action="store_true", help="Requires an open Tessoa folder tab")
    args = parser.parse_args()
    with TemporaryDirectory() as tmp:
        check(Path(tmp), args.live)
