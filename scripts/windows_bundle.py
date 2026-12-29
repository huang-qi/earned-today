"""Build and smoke-test the portable x64 MSVC package. Never publish it."""
from hashlib import sha256
from io import BytesIO
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from urllib.request import urlopen
from zipfile import ZIP_DEFLATED, ZipFile

ROOT = Path(__file__).resolve().parents[1]
SDL = "3.4.14"
SDK = f"SDL3-devel-{SDL}-VC.zip"
URL = f"https://github.com/libsdl-org/SDL/releases/download/release-{SDL}/{SDK}"
DIGEST = "2fe279e70d426e9c644b625acb3083eb3cfb263a92f2c5718aff18d24a8b6e96"


def sdk_files(raw):
    if sha256(raw).hexdigest() != DIGEST:
        raise ValueError(f"{SDK} 校验不符")
    with ZipFile(BytesIO(raw)) as source:
        base = f"SDL3-{SDL}/lib/x64/"
        return {name: source.read(base + name) for name in ("SDL3.lib", "SDL3.dll")}


def prepare(env):
    host = subprocess.check_output(["rustc", "-vV"], text=True).splitlines()
    if "host: x86_64-pc-windows-msvc" not in host:
        raise ValueError("请使用 Windows x64 MSVC Rust 工具链")
    lib = ROOT / "target" / "sdl" / SDL
    lib.mkdir(parents=True, exist_ok=True)
    cache = lib / SDK
    if cache.exists():
        files = sdk_files(cache.read_bytes())
    else:
        with urlopen(URL, timeout=60) as response:
            raw = response.read()
        files = sdk_files(raw)
        cache.write_bytes(raw)
    for name, data in files.items():
        (lib / name).write_bytes(data)
    # An encoded argument preserves spaces in the checkout path.
    env["CARGO_ENCODED_RUSTFLAGS"] = f"-Lnative={lib}"
    env["SDL3_NO_PKG_CONFIG"] = env["VCPKGRS_DISABLE"] = "1"
    env["AWS_LC_SYS_PREBUILT_NASM"] = "1"
    env["PATH"] = str(lib) + os.pathsep + env["PATH"]
    return lib / "SDL3.dll"


def package(output, dll, env):
    subprocess.run(["cargo", "build", "--locked", "--release"], env=env, check=True)
    files = {
        "工位爆金币.exe": ROOT / "target/release/earned-today.exe",
        "SDL3.dll": dll,
        "LICENSE": ROOT / "LICENSE",
        "ASSETS.md": ROOT / "ASSETS.md",
        "THIRD-PARTY-NOTICES.txt": ROOT / "THIRD-PARTY-NOTICES.txt",
        "OFL.txt": ROOT / "resources/OFL.txt",
        "MaShanZheng-OFL.txt": ROOT / "resources/album/pond/finishes/fonts/MaShanZheng-OFL.txt",
        "NotoSansSC-OFL.txt": ROOT / "resources/album/pond/finishes/fonts/NotoSansSC-OFL.txt",
        "SDL-LICENSE.txt": ROOT / "resources/SDL-LICENSE.txt",
    }
    output.mkdir(parents=True, exist_ok=False)
    dest = output / "工位爆金币-windows-x64.zip"
    with ZipFile(dest, "x", compression=ZIP_DEFLATED) as archive:
        for name, path in files.items():
            archive.write(path, name)
    with TemporaryDirectory(prefix="挂件 测试 ") as work, ZipFile(dest) as archive:
        folder = Path(work)
        for name in files:
            (folder / name).write_bytes(archive.read(name))
        # Exercise the DLL next to the EXE without the SDK directory on PATH.
        test_env = dict(env, PATH=os.environ["PATH"], APPDATA=str(folder / "profile"),
                        SDL_VIDEO_DRIVER="dummy", SDL_RENDER_DRIVER="software",
                        SDL_AUDIO_DRIVER="dummy")
        subprocess.run([folder / "工位爆金币.exe", "--smoke-test"], cwd=folder,
                       env=test_env, timeout=20, check=True)
    print(f"Windows x64 ZIP 首帧检查通过  {dest}")
    print(f"SHA-256  {sha256(dest.read_bytes()).hexdigest()}")
