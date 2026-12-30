# Windows 11 x64测试版

[下载Windows 11 x64测试版](https://github.com/huang-qi/earned-today/releases/download/v0.15.0-beta.1/Earned-Today-0.15.0-beta.1-Windows-x64.zip) · [安装说明](install.md#windows)

Windows使用SDL3绘制。已通过自动打包和解压后的首帧检查，仍需实机验证透明窗口、多屏缩放、中文输入和托盘。测试版未做Windows代码签名。

## 维护者获取候选包

在GitHub的Actions中选择[Desktop checks](../.github/workflows/rust.yml)，点Run workflow，选择`main`。Windows和Mac分别执行测试和打包。在成功的Windows任务日志中找到SHA-256，从本次运行的Artifacts下载`工位爆金币-windows-x64.zip`，核对提交和摘要。文件保留7天。登录后拥有仓库读取权限的用户可[下载构建产物](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts)。提交和拉取请求仅执行检查。

在下载目录的PowerShell中核对文件。

```powershell
Get-FileHash -Algorithm SHA256 '.\工位爆金币-windows-x64.zip'
```

解压整个ZIP，保留同目录的`SDL3.dll`和许可文件，双击`工位爆金币.exe`。测试版使用`%APPDATA%\earned-today-beta\`保存设置、图鉴和已安装外观。反馈时请用示例工资和脱敏截图。

## 图鉴

Windows通过默认浏览器打开本地静态快照。请在挂件领取开工礼物，再重新打开图鉴查看进度。快照不提供附金额、设置心愿角色或修改纪念日。切换隐藏状态后，已打开的网页仍保留此前的内容。共享屏幕前请关闭旧页面。

## 在Windows上自行构建

安装稳定版Rust及rustfmt，使用`x86_64-pc-windows-msvc`工具链，准备Visual Studio的C++桌面开发工具、Windows SDK、CMake、Node.js和uv。在仓库根目录运行以下命令，输出目录须为新目录。

```powershell
node tests/album-privacy.mjs
uv run --no-project scripts/verify.py --package build/windows-test
```

[打包脚本](../scripts/windows_bundle.py)校验[SDL 3.4.14的VC开发包](https://github.com/libsdl-org/SDL/releases/expanded_assets/release-3.4.14)，使用x64库。生成ZIP后，脚本将其解压到含中文和空格的临时路径，移除开发库搜索路径，使用临时配置、虚拟显示和软件渲染执行`--smoke-test`。应用用示例工资绘制一帧后退出，异常退出或超过20秒均判失败。

## 实机验收

在没有开发工具的Windows 11 x64标准用户账户中测试下载的原包。记录提交、ZIP摘要、系统版本、显示器及缩放、测试结果和未测项。

- [ ] 断网首启，检查应用启动、透明背景和系统提示。保存示例作息，退出并重新打开，核对工资、位置与隐藏状态。
- [ ] 在100%、125%、150%、200%缩放下测试点击、拖动、迷你模式、预览与设置。双屏之间拖动，断开副屏后通过托盘找回挂件。
- [ ] 使用中文输入法输入`1.8万`，检查保存、取消、退格和粘贴。核对午休、下班、休眠恢复后的金额和战利品。
- [ ] 试玩四套外观，测试日夜切换、减少动效和隐藏金额。用文件选择和拖放分别导入[兔骑士示例](../examples/rabbit-v1.zip)，验证重启及移除。
- [ ] 检查开工礼物、图鉴快照和隐私模式。核对退出后无残留进程或托盘图标。
