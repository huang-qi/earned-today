# 工位爆金币

把今天已赚的工资换成一桌战利品。橘猫和雪狐在池塘钓鱼，两位兔骑士在森林打怪。点击角色可以试玩，拖动挂件可以移动，点一下底部的小物件就能把它们弹起来。

<img src="resources/cat-preview.png" width="296" alt="橘猫在荷塘钓鱼"> <img src="resources/fox-preview.png" width="296" alt="雪狐在冰湖钓鱼">

<img src="resources/forest-preview.png" width="296" alt="青苔森林的兔骑士"> <img src="resources/autumn-preview.png" width="296" alt="枫糖森林的兔骑士">

**0.15.0-beta.1** · 首批测试面向Apple Silicon Mac。当前提供[源代码](https://github.com/huang-qi/earned-today/archive/refs/heads/main.zip)和[本机构建说明](#从源码构建)。[Windows 11 x64](docs/windows.md)处于移植验证阶段。

## 开始使用

1. 解压Mac测试包，把「工位爆金币 Beta」拖到应用程序文件夹。首次使用显示示例工资。点顶部角色或「投一枚」就能看到收获动作。
2. 点金额，输入月薪或年薪，设置工作日、上下班时间和午休。例如月薪可以输入`1.8万`。点「保存」后重新计算当天进度。
3. 点齿轮，在「角色与画面」切换角色。「收获与声音」可以改变收获频率，音效默认关闭。「显示与隐私」可以减少动效或调整小数位数。
4. 点眼睛隐藏收入和收藏。点缩小按钮进入迷你模式。通过菜单栏找回挂件，右键或菜单栏均可退出。

按工作时间分摊时，月薪平均分到当月选中的工作日，午休暂停。全天均摊时，月薪平均分到当月的每一天。年薪按12个月均分。两种方式都用于估算，暂不处理调休、跨夜班和节假日例外。

## 收工图鉴

Mac挂件有焦点时按`⌘G`。四位内置角色各有30张卡，合计120张，其中20张使用全幅插画。每个自然日可以主动拆一次开工礼物，首次必得角色卡。每五个计薪日有一次高级奖励，累计万枚可提前领取本轮奖励。首次入藏日期与重复次数保存在本机。

示例工资和手动试玩不积累收藏。没有对应卡组的社区外观仍能计薪和收获。图鉴中的「今日收工」可以自拟标题并分享，默认隐藏金额。勾选金额仅对当前预览生效，切换卡片、改标题、切离窗口或导出后会清除。已经保存或分享的图片保留导出时的内容。

<a id="appearance-pack"></a>
## 外观与社区

将[兔骑士示例](examples/rabbit-v1.zip)拖入挂件，或在设置中导入ZIP。外观可以安装、更新、回退或移除。用户选择的来源与内置外观分开保存。打开商城时从[公开目录](catalog/v1/index.json)读取索引和预览，点下载后才获取ZIP。首批提供兔骑士示例，欢迎[提交原创外观](https://github.com/huang-qi/earned-today/issues/new?template=appearance.yml)。将环境变量`EARNED_CATALOG_URL`设为空字符串即可切换为离线示例。

**想把自己的角色放到桌面上？** 准备一张横图、角色名和署名，按[一张图制作皮肤](docs/skin-guide.md)生成可直接导入的ZIP。请人制作动画时，可以直接填写[外观需求单](docs/skin-brief.md)。

制作动态外观可复制[示例目录](examples/rabbit/)，修改署名、标识和素材。[清单规范](schemas/appearance-v1.schema.json)和[投稿流程](docs/appearance-publishing.md)列出了尺寸、版本和审核要求。每个包只包含清单和PNG图片，卡组另行管理。

## 存储与卸载

工资、作息、图鉴和已安装外观仅保存在本机，使用挂件无需注册。请在反馈问题时使用示例工资。Mac测试版的数据目录为`~/Library/Application Support/earned-today-beta/`，与早期完整版分开。退出后移除应用即可卸载。保留数据目录可以在下次安装时继续使用原设置和收藏。

## 从源码构建

在Apple Silicon Mac上准备稳定版Rust、rustfmt、Xcode命令行工具、SDL3、pkg-config、uv和Node.js。可用`brew install sdl3 pkg-config`准备桌面依赖。打包目录应为新目录。

```sh
cargo run --locked --release
node tests/album-privacy.mjs
uv run --no-project scripts/verify.py --package build/mac-beta
```

本机默认使用临时签名。[Mac签名、公证与版本验收](docs/release-checklist.md) · [Windows构建](docs/windows.md)

## 许可

程序代码和技术文档采用[MIT许可证](LICENSE)。[四套美术的许可范围](ASSETS.md)涵盖随项目非商业使用及再分发，单独转载或商业使用需另行获得许可。第三方组件见[许可声明](THIRD-PARTY-NOTICES.txt)。
