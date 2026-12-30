# 下载与安装

[Mac · Apple Silicon](https://github.com/huang-qi/earned-today/releases/download/v0.15.0-beta.1/Earned-Today-0.15.0-beta.1-macOS-arm64.zip) · [Windows 11 · x64](https://github.com/huang-qi/earned-today/releases/download/v0.15.0-beta.1/Earned-Today-0.15.0-beta.1-Windows-x64.zip) · [全部文件与SHA-256](https://github.com/huang-qi/earned-today/releases/tag/v0.15.0-beta.1)

安装包解压后使用，外观包保留ZIP直接导入。首次启动用示例工资即可体验。

<a id="mac"></a>
## Mac首次打开

解压后，将「工位爆金币 Beta」拖到「应用程序」。本版只有本地临时签名，尚无Developer ID签名和Apple公证。如果macOS提示无法验证开发者，确认下载来源后，前往「系统设置 → 隐私与安全性」，找到本应用并点「仍要打开」。[Apple操作说明](https://support.apple.com/zh-cn/102445)

<details>
<summary>终端安装方式 · 仅适用于此版本的Mac下载包</summary>

请将上面的原始ZIP保留在「下载」文件夹，文件名保持不变。确认信任本项目后，整段复制到终端运行。命令先比对SHA-256，只移除这份已核对ZIP的下载隔离标记，再解压到新目录并检查临时签名。无需管理员权限，系统的其他安全设置保持原样。Finder选中应用后，将它拖到「应用程序」即可。

```sh
(
  set -e
  cd "$HOME/Downloads"
  zip="Earned-Today-0.15.0-beta.1-macOS-arm64.zip"
  sha="26a0af118988fdddccc550b0a79206795f4e6bd05d967d43e3c478256c143308"
  printf '%s  %s\n' "$sha" "$zip" | /usr/bin/shasum -a 256 -c -
  if /usr/bin/xattr -p com.apple.quarantine "$zip" >/dev/null 2>&1; then
    /usr/bin/xattr -d com.apple.quarantine "$zip"
  fi
  dest=$(mktemp -d "$HOME/Downloads/Earned-Today.XXXXXXXX")
  /usr/bin/ditto -x -k "$zip" "$dest"
  app="$dest/工位爆金币 Beta.app"
  /usr/bin/codesign --verify --deep --strict "$app"
  /usr/bin/open -R "$app"
)
```

如果校验失败，请停止安装，从本页重新下载。若系统报告检测到恶意软件或文件被改动，请勿运行。

</details>

<a id="windows"></a>
## Windows首次打开

右键ZIP选择「全部提取」，保留整个目录。双击「工位爆金币.exe」，同目录的SDL3.dll必须保留。该版本未使用Windows代码签名证书。图鉴通过本地网页快照打开，在挂件领取奖励后重新打开查看。


## 测试范围

| 平台 | 已验证 | 还需验证 |
| --- | --- | --- |
| Apple Silicon Mac | 应用解压、本地签名完整性、启动、四个角色、原生图鉴切换窗口时清除金额、重启恢复 | 不同机型及多屏体验 |
| Windows 11 x64 | MSVC构建、ZIP校验、含中文和空格的目录、独立存档和虚拟显示下首帧渲染 | 真实桌面透明效果、多屏缩放、中文输入和托盘 |

[公开构建日志](https://github.com/huang-qi/earned-today/actions/runs/52691392521) · [报告问题](https://github.com/huang-qi/earned-today/issues/new?template=bug.yml)

<a id="data"></a>
## 存档与卸载

先在右键菜单或系统托盘退出。Mac移除应用，Windows移除整个解压目录。保留数据目录，下次安装可以继续使用设置与收藏。需要迁移时先退出应用，再备份整个目录。

- Mac使用 `~/Library/Application Support/earned-today-beta/`
- Windows使用 `%APPDATA%\earned-today-beta\`
