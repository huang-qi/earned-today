# 在 GitHub 提交和分发外观

[素材规格与示例清单](../README.md#appearance-pack) · [兔骑士源文件](../examples/rabbit/) · [静态目录](../catalog/v1/index.json)

## 网页投稿

已有角色 ZIP 的作者只需一个 GitHub 账号，无需安装 Git 或生成目录文件。

1. 将 ZIP 拖到挂件上，检查预览、收获动作和战利品。初次制作可从[兔骑士模板](../examples/rabbit-v1.zip)开始，按[素材规格](../README.md#appearance-pack)替换图片、署名和角色信息。
2. 在公开外观仓库点 **Issues → New issue → 外观投稿**，标题写主题、角色和版本。在「外观包」里拖入一个 ZIP，或贴无需登录的 HTTPS 下载链接。包内文件直接放在根目录。ZIP 和解压后的素材各不超过 16 MiB，为目录重新打包预留少量空间。
3. 填写主题 ID、角色 ID、版本、署名、逐项素材来源和已测平台。可附日景、夜景和收获预览。上传前先隐藏金额，检查截图、文件名与图片元数据。公开仓库的[附件上传后即可公开访问](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/attaching-files)。
4. 提交后可在同一条 Issue 补图、换包或查看审核意见。维护者核验并发布目录后，其他用户才能在挂件中下载。

## 通过 PR 投稿

1. 复制 `examples/rabbit/` 到 `examples/<角色目录>/`。每个子目录只放一个角色的源文件。顶层的 `examples/rabbit-v1.zip` 是独立的制作模板，生成器跳过它。
2. 在 `manifest.json` 中使用自己的作者名、主题 ID 和角色 ID。多个角色可以共用同一个主题 ID 和主题名称。角色的首版 `version` 填 1，`schemaVersion` 固定为 1。替换日景、头像和战利品。未提供预览图时，生成器取待机首帧。
3. 检查所有素材、截图、文件名和 PNG 元数据。只提交准备公开的作品与署名，不提交个人资料、工资、作息、设置文件、访问令牌或本机路径。
4. 从仓库根目录运行下列命令，把第一行中的 `rabbit` 改成自己的目录名。

```sh
uv run --no-project scripts/check_appearance.py examples/rabbit
uv run --no-project scripts/build_catalog.py
uv run --no-project scripts/build_catalog.py --check
uv run --no-project scripts/verify.py --community-only
```

5. 在同一个 PR 中提交角色源目录、`catalog/v1/index.json`、对应的 ZIP 和 PNG。说明新增或修改了什么，附日夜效果和素材来源。用示例工资截图。不要直接改生成文件。

同一目录来源下，`theme.id` 和 `role.id` 一起标识角色。更新时保持这两个 ID 不变，递增 `version`。只改名字、说明或预览也要升版。若脚本列出旧文件，先确认它们确属旧版，移出工作树中的 `catalog/v1/` 后再生成。保留原来的 `index.json` 用于版本比对。历史版本可从已合并的 Git 提交恢复。下架后请勿复用旧版本号。

## 维护者验收

### 接收网页来稿

在外观仓库启用 Issues，把[投稿表单](../.github/ISSUE_TEMPLATE/appearance.yml)放在默认分支。可把下面的[表单直达地址](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/creating-an-issue)用于投稿入口，替换仓库所有者和仓库名。

```text
https://github.com/OWNER/REPO/issues/new?template=appearance.yml
```

核对署名、来源和预览，手动下载 ZIP。用下列命令检查本地文件。第一行只校验，第二行适用于拟收录的新角色，校验通过才会导出到你指定的新目录。请将示例路径和目录名换成实际值。

```sh
uv run --no-project scripts/review_appearance.py ~/Downloads/role.zip
uv run --no-project scripts/review_appearance.py ~/Downloads/role.zip --out examples/my-role
```

收件脚本只读取本地来稿，按目录生成器的规则校验素材，不请求投稿链接，不执行包内文件，不覆盖已有目录。更新已有角色时，先导出到仓库外的新目录，对照旧稿核对作者、ID 和版本，再替换对应源目录。按上文 PR 步骤生成并检查目录，在 PR 中关联原 Issue。工作流不读取 Issue 附件。

### 合并前检查

- [只读工作流](../.github/workflows/appearances.yml) 在相关 PR 和主分支变动时检查生成物，与目标分支已有目录核对版本。它不推送、不上传发布包，也不使用发布凭据。规则和工作流本身的修改需单独审查。涉及自动化时参考 [GitHub 事件说明](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows) 和 [uv 的 GitHub Actions 配置](https://docs.astral.sh/uv/guides/integration/github/)。
- 目录最多收录 500 个角色，索引上限 512 KiB，预览图上限 256 KiB，ZIP 上限 16 MiB，清单上限 64 KiB。除可选的动效强度 `effects.intensity` 外，数值字段使用整数。ZIP 按固定文件名顺序、时间和权限写入，PNG 保留原始字节。导出的 ZIP 文件名和预览图文件名均带版本号。
- 人工检查主题和角色是否重名、作品来源、署名及画面是否适合发布。用本地 ZIP 验证导入、试玩、日夜切换、掉落、换算和重启保留。更新包还应测试旧版本升级和回退。
- 下架和改 ID 会改变角色在目录中的身份或可用性，需检查历史记录。对同一版本不要替换远端文件。需要回退画面时，用旧素材发布一个更高的版本号。

## 分发静态目录

主仓库可以保持私有。面向公开用户时，可把经过审核的 `catalog/v1/` 单独放入公开的外观仓库，或放在支持直接访问的 HTTPS 静态站点。无需公开应用源码仓库，也无需给用户发放访问令牌。先上传新版 ZIP 和预览图，确认可访问后最后更新索引，旧文件保留到旧索引缓存过期。当前工作流仅校验，发布须另行执行。

配置 `EARNED_CATALOG_URL` 为完整的 `index.json` 地址。把下例中的 `OWNER`、`REPO`、`REF` 分别换成外观仓库的所有者、仓库名和分支或提交号。分支随发布更新，提交号适合固定版本验收。

```sh
export EARNED_CATALOG_URL="https://raw.githubusercontent.com/OWNER/REPO/REF/catalog/v1/index.json"
cargo run --locked --release
```

正式打包时可以把同一个环境变量传给应用仓库的 Mac 打包脚本。启动时设置的环境变量优先。索引和所有文件必须同目录，返回 HTTP 200，地址不带令牌、查询参数或重定向。索引中的 `url` 与 `preview` 只填文件名。客户端依据 `bytes`、`sha256` 和 `previewSha256` 核对文件，请使用可信的目录来源。

### 本机测试

无需发布即可测试。先在仓库根目录运行只监听回环地址的静态服务器。

```sh
python3 -m http.server 8765 --bind 127.0.0.1 --directory catalog/v1
```

在另一个终端从应用仓库启动挂件。

```sh
EARNED_CATALOG_URL=http://127.0.0.1:8765/index.json cargo run --locked --release
```

确认浏览目录时只请求索引和预览，点下载后才请求 ZIP。按 Ctrl+C 停止静态服务器，重启挂件，确认已安装角色仍可离线使用。


在应用源码中还可以运行下面的独立检查。它只读取本机回环地址，在临时存档逐个校验预览、下载、安装和离线重读。

```sh
EARNED_TEST_CATALOG_URL=http://127.0.0.1:8765/index.json cargo test --locked --release staged_catalog_round_trip -- --ignored --nocapture
```
