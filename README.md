<p align="center">
  <img src="docs/showcase/hero.jpg" width="100%" alt="工位爆金币 · 每赚一元，钓起一枚金币">
</p>

<p align="center">
  <a href="https://github.com/huang-qi/earned-today/releases/download/v0.15.0-beta.1/Earned-Today-0.15.0-beta.1-macOS-arm64.zip"><img src="docs/showcase/mac.png" width="43%" alt="下载 Mac 版 · Apple Silicon"></a>&nbsp;&nbsp;
  <a href="https://github.com/huang-qi/earned-today/releases/download/v0.15.0-beta.1/Earned-Today-0.15.0-beta.1-Windows-x64.zip"><img src="docs/showcase/windows.png" width="43%" alt="下载 Windows 11 x64 版"></a>
</p>

<p align="center">
  <a href="https://github.com/huang-qi/earned-today/releases/tag/v0.15.0-beta.1">0.15.0 Beta 1</a>　·　<a href="docs/install.md">安装和首次打开</a>　·　<a href="docs/skin-guide.md">自制皮肤</a>　·　<a href="https://github.com/huang-qi/earned-today/issues/new?template=bug.yml">反馈问题</a>
</p>

**工位爆金币**是我出于个人爱好做的一款桌面工资挂件。填好工资和上下班时间，看着橘猫钓鱼、狗头补兵、凯丽强化铁勺。攒够一个面值，战利品就掉进桌面。点一下眼睛，金额和收藏一起隐藏。

欢迎非营利分享和分发。如果遇到Bug，欢迎[提Issue](https://github.com/huang-qi/earned-today/issues/new?template=bug.yml)。附上系统版本和复现步骤就好，截图时记得隐藏工资。

| [Mac版下载](https://github.com/huang-qi/earned-today/releases/download/v0.15.0-beta.1/Earned-Today-0.15.0-beta.1-macOS-arm64.zip) | [Windows版下载](https://github.com/huang-qi/earned-today/releases/download/v0.15.0-beta.1/Earned-Today-0.15.0-beta.1-Windows-x64.zip) |
| :--- | :--- |
| Apple Silicon（M系列）。解压后拖入「应用程序」。临时签名，未经Apple公证。[首次打开与终端命令](docs/install.md#mac) | Windows 11 x64。右键选择「全部提取」，双击「工位爆金币.exe」。请保留同目录的SDL3.dll。[验证情况](docs/install.md#windows) |

## 今天谁陪你上班？

| 橘猫 · 池塘钓鱼 | 狗头 · LOL | 凯丽 · DNF强化 |
| :---: | :---: | :---: |
| ![橘猫收竿](docs/showcase/cat.gif) | ![狗头补兵和炮车彩蛋](docs/showcase/pass.gif) | ![凯丽强化铁勺](docs/showcase/forge.gif) |
| 随应用附带 | [下载狗头 ZIP](https://raw.githubusercontent.com/huang-qi/earned-today/main/catalog/v1/rift.lol-pass-v1.zip) | [下载凯丽 ZIP](https://raw.githubusercontent.com/huang-qi/earned-today/main/catalog/v1/studio.dungeon-kiri-v3.zip) |

| 红狼 · 三角洲行动 | 德克萨斯 · 明日方舟 | 鲁班七号 · 王者荣耀 |
| :---: | :---: | :---: |
| ![红狼](catalog/v1/desk.delta-wolf-v3.png) | ![德克萨斯](catalog/v1/desk.ark-texas-v3.png) | ![鲁班七号](catalog/v1/desk.hok-luban-v4.png) |
| [下载红狼 ZIP](https://raw.githubusercontent.com/huang-qi/earned-today/main/catalog/v1/desk.delta-wolf-v3.zip) | [下载德克萨斯 ZIP](https://raw.githubusercontent.com/huang-qi/earned-today/main/catalog/v1/desk.ark-texas-v3.zip) | [下载鲁班七号 ZIP](https://raw.githubusercontent.com/huang-qi/earned-today/main/catalog/v1/desk.hok-luban-v4.zip) |

打开 **设置 → 角色与画面 → 商城**，选择角色并下载，点「保存」。也可以把上面的外观ZIP直接拖到挂件上。外观包保持压缩，安装后可以离线使用。

[浏览全部25套外观 · 9个主题](docs/skins.md)　·　[下载兔骑士示例](https://raw.githubusercontent.com/huang-qi/earned-today/main/catalog/v1/demo.forest-rabbit-v1.zip)　·　[投稿原创外观](https://github.com/huang-qi/earned-today/issues/new?template=appearance.yml)

## 从上班到收工

- **点金额**，填写月薪或年薪、工作日和午休。例如月薪可写`1.8万`。按工作时间计薪时午休暂停，全天均摊时从零点开始累计。年薪按12个月均分，估算暂不处理跨夜班和调休。
- **点角色**，提前看一次收获动作。点底部的战利品会把它们弹起来。每枚可以设为0.1、1或10元。音效默认关闭。
- **点眼睛**，隐藏收入与收藏。缩成迷你挂件后仍可一键隐藏。右键菜单或系统托盘可退出或找回挂件。
- **打开收工图鉴**，领取开工礼物，给今天做张收工卡。Mac上可按`⌘G`。四个内置角色共有120张卡，其中20张有全幅插画。社区外观可以计薪和收获，配套卡组需单独收录。

<img src="docs/showcase/cards.jpg" width="100%" alt="橘猫与兔骑士的角色卡插画">

示例工资和试玩不累计收藏。每日首次开工可领取礼物，每五个计薪日一次高级奖励，累计万枚可提前领取本轮奖励。Mac收工卡默认隐藏金额，勾选金额后，切卡、改标题、离开窗口或导出都会清除本次预览的金额。Windows图鉴为本地快照，[详见Windows说明](docs/windows.md)。

工资、作息与收藏保存在本机。只在打开商城时读取目录和预览，点击下载后才获取外观包。[存档位置和卸载](docs/install.md#data)

<a id="appearance-pack"></a>
## 用自己的图做皮肤

准备一张横图、角色名、英文ID和署名，按[单图制作指南](docs/skin-guide.md)生成静态外观。请人制作动画时可填写[外观需求单](docs/skin-brief.md)。动态外观作者可以从[兔骑士模板](examples/rabbit/)开始，参阅[格式规范](schemas/appearance-v1.schema.json)和[投稿流程](docs/appearance-publishing.md)。外观包仅包含清单和PNG图片。

## 从源码构建

在Apple Silicon Mac上准备稳定版Rust、rustfmt、Xcode命令行工具、SDL3、pkg-config、uv和Node.js。可用`brew install sdl3 pkg-config`准备桌面依赖。打包目录应为新目录。

```sh
cargo run --locked --release
node tests/album-privacy.mjs
uv run --no-project scripts/verify.py --package build/mac-beta
```

本机默认使用临时签名。[Mac签名、公证与版本验收](docs/release-checklist.md) · [Windows构建](docs/windows.md)

## 许可

程序代码和技术文档采用[MIT许可证](LICENSE)。[四套内置美术的许可范围](ASSETS.md)涵盖随项目非商业使用及再分发，单独转载或商业使用需另行获得许可。第三方组件见[许可声明](THIRD-PARTY-NOTICES.txt)。
