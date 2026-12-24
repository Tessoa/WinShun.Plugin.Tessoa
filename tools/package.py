"""在 Windows x64 构建用户可以直接导入的安装包。只打包白名单内的文件。"""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "dist"


def main():
    os.chdir(ROOT)
    manifest = json.loads(Path("plugin.json").read_bytes())
    project = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version=1"]
    ))
    licenses = []
    for dep in project["packages"]:
        folder = Path(dep["manifest_path"]).parent
        if folder == ROOT:
            if dep["version"] != manifest["version"]:
                raise ValueError("Cargo.toml and plugin.json versions differ")
            continue
        if "MIT" not in dep["license"]:
            raise ValueError(f"Review license for {dep['name']}")
        licenses.append(f"{dep['name']} {dep['version']}\n{dep['repository']}")
        licenses.append((folder / "LICENSE-MIT").read_text(encoding="utf-8"))
        if "Unicode-3.0" in dep["license"]:
            licenses.append((folder / "LICENSE-UNICODE").read_text(encoding="utf-8"))

    # 不要求用户安装 Visual C++ 运行库，发行文件中的编译路径不带开发者用户名。
    flags = ["-Ctarget-feature=+crt-static", "-Clink-arg=/Brepro",
             "-Clink-arg=/PDBALTPATH:%_PDB%", f"--remap-path-prefix={ROOT}=.",
             f"--remap-path-prefix={Path.home()}=/build"]
    env = dict(os.environ, CARGO_ENCODED_RUSTFLAGS="\x1f".join(flags))
    arch = "x86_64-pc-windows-msvc"
    subprocess.run(["cargo", "build", "--locked", "--release", "--target", arch],
                   check=True, env=env)
    exe = manifest["runtime"]["program"]
    binary = (Path(project["target_directory"]) / arch / "release" / exe).read_bytes()
    if str(Path.home()).lower().encode() in binary.lower():
        raise ValueError("Local home path found in release binary")

    assets = ["plugin.json", "tessoa.png", "tessoa.dark.png", "LICENSE", "README.md"]
    files = {name: Path(name).read_bytes() for name in assets}
    files["THIRD-PARTY-NOTICES.txt"] = "\n\n".join(licenses).encode("utf-8")
    files[exe] = binary
    DIST.mkdir(exist_ok=True)
    output = DIST / f"{manifest['id']}-{manifest['version']}.wsplugin"
    with zipfile.ZipFile(output, "w") as archive:
        for name, data in files.items():
            archive.writestr(zipfile.ZipInfo(name), data, compress_type=zipfile.ZIP_DEFLATED)
    digest = hashlib.sha256(output.read_bytes()).hexdigest()
    checksum = f"{digest}  {output.name}\n"
    (DIST / "SHA256SUMS.txt").write_text(checksum, encoding="ascii")
    print(checksum, end="")


if __name__ == "__main__":
    main()
