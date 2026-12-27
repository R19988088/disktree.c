//! Chinese text for the app's English strings.
//!
//! Generated from the translation table; each arm is `English => 中文`,
//! and a missing arm falls back to the English at its call site.

pub(super) fn zh(en: &str) -> Option<&'static str> {
    match en {
        " · v{v}" => Some(" · v{v}"),
        " · {host} · read-only" => Some(" · {host} · 只读"),
        "+{more} smaller" => Some("另有 {more} 个更小的"),
        "+{} more" => Some("另有 {} 个"),
        "+{} more on the review screen" => Some("还有 {} 个在检查屏幕中显示"),
        ", and a whole drive several times faster" => {
            Some("，整块磁盘还能快好几倍")
        }
        "1 {unit} ago" => Some("1 {unit}前"),
        "?, esc or a click outside closes · {} · {}" => {
            Some("?、Esc 或点击外部关闭 · {} · {}")
        }
        "A permanent deletion always asks first" => Some("永久删除总会先确认"),
        "Acted on" => Some("将处理"),
        "Age" => Some("时间"),
        "Agent scratch" => Some("智能体临时文件"),
        "Back" => Some("返回"),
        "Back or forward, as do the mouse's side buttons" => {
            Some("后退或前进，鼠标侧键同样可以")
        }
        "Browse…" => Some("浏览…"),
        "Building initial index — preview is provisional" => {
            Some("正在建立初始索引 — 预览为临时结果")
        }
        "Building the treemap" => Some("正在构建矩形图"),
        "Cache" => Some("缓存"),
        "Cancel" => Some("取消"),
        "Cannot open that local directory." => Some("无法打开该本地目录。"),
        "Checking remote scanner" => Some("正在检查远程扫描器"),
        "Choose a source. Then choose a root." => {
            Some("先选择来源，再选择根目录。")
        }
        "Choose another directory to scan" => Some("选择其他要扫描的目录"),
        "Choose source…" => Some("选择来源…"),
        "Close" => Some("关闭"),
        "Close Window" => Some("关闭窗口"),
        "Code" => Some("代码"),
        "Connect" => Some("连接"),
        "Connect to the SSH host before scanning." => {
            Some("扫描前请先连接到 SSH 主机。")
        }
        "Connecting over SSH" => Some("正在通过 SSH 连接"),
        "Copied remote install command" => Some("已复制远程安装命令"),
        "Copy as path" => Some("复制为路径"),
        "Copy as prompt" | "copy as prompt" => Some("复制为提示词"),
        "Copy command" => Some("复制命令"),
        "Copy delete script" => Some("复制删除脚本"),
        "Delete" => Some("删除"),
        "Delete permanently" => Some("永久删除"),
        "Delete {count} {noun}…" => Some("删除 {count} 个{noun}…"),
        "Delete {} items permanently?" => Some("永久删除 {} 个项目？"),
        "Delete “{}” permanently?" => Some("永久删除“{}”？"),
        "Deleted at once, like rm -rf. Nothing is recoverable." => {
            Some("立即删除，如同 rm -rf。无法恢复。")
        }
        "Depth {depth}" => Some("层级 {depth}"),
        "Dirs" => Some("目录数"),
        "Disk" | "Drives" => Some("磁盘"),
        "Disk usage or apparent size" => Some("磁盘占用或表观大小"),
        "Documents" => Some("文档"),
        "Done" => Some("完成"),
        "Draw fewer or more levels at once" => Some("一次绘制更少或更多的层级"),
        "Drive: {label}" => Some("磁盘：{label}"),
        "Enter an SSH alias or user@host and connect to list its mounts. Remote scans are read-only." => {
            Some(
                "输入 SSH 别名或 user@host 并连接以列出其挂载点。远程扫描为只读。",
            )
        }
        "Enter an absolute directory path." => Some("请输入绝对目录路径。"),
        "Expanding scan" => Some("正在扩展扫描"),
        "Expanding {host}" => Some("正在扩展 {host}"),
        "File" | "file" | "files" => Some("文件"),
        "Files" => Some("文件数"),
        "Filling remaining folders — keep browsing" => {
            Some("正在填充其余文件夹 — 可继续浏览")
        }
        "Filter by name" => Some("按名称筛选"),
        "Filter by name: only matches keep their colour; enter shows only them" => {
            Some("按名称筛选：仅匹配项保留颜色；Enter 只显示匹配项")
        }
        "Folder path" => Some("文件夹路径"),
        "Folders" | "folder" | "folders" => Some("文件夹"),
        "Forward" => Some("前进"),
        "Free space is not available here" => Some("此处无法获取可用空间"),
        "Go" => Some("前往"),
        "Go up one directory" => Some("返回上一级目录"),
        "Goes with {ancestor}" => Some("随 {ancestor} 一起"),
        "Hidden" => Some("隐藏"),
        "Hidden files" => Some("显示隐藏文件"),
        "Hide Others" => Some("隐藏其他"),
        "Hide disktree" => Some("隐藏 disktree"),
        "Home" | "Home directory" => Some("主目录"),
        "Include or skip hidden entries" => Some("包含或跳过隐藏项"),
        "Indexing remotely" => Some("正在远程建立索引"),
        "Indexing stopped" => Some("索引已停止"),
        "Indexing · incomplete" => Some("索引中 · 尚未完成"),
        "Inside a marked directory" => Some("位于已标记目录内"),
        "Inside marked {ancestor}" => Some("位于已标记的 {ancestor} 内"),
        "Install on {host}" => Some("安装到 {host}"),
        "Installing disktree-cli on {host}…" => {
            Some("正在 {host} 上安装 disktree-cli…")
        }
        "Interface zoom" => Some("界面缩放"),
        "Kept back" => Some("已保留"),
        "Keyboard and mouse" => Some("键盘与鼠标"),
        "Kind" => Some("类型"),
        "Language" => Some("语言"),
        "Language: {}" => Some("语言：{}"),
        "Last write" => Some("最后修改"),
        "Levels drawn at once · [ and ]" => Some("一次绘制的层数 · [ 和 ]"),
        "Listing mounts…" => Some("正在列出挂载点…"),
        "Live overview · incomplete · top-level contributions" => {
            Some("实时概览 · 尚未完成 · 仅顶层贡献")
        }
        "Local or SSH · one mount at a time · no background scan" => {
            Some("本地或 SSH · 一次一个挂载点 · 无后台扫描")
        }
        "Locations" => Some("位置"),
        "Magnify, shrink, or reset the view" => Some("放大、缩小或重置视图"),
        "Mark for removal" => Some("标记待删除"),
        "Mark for removal · Space" => Some("标记待删除 · 空格"),
        "Mark or unmark the tile you point at" => {
            Some("标记或取消标记指向的方块")
        }
        "Mark without moving the selection" => Some("标记但不移动当前选择"),
        "Marked" => Some("已标记"),
        "Marked for removal" => Some("已标记待删除"),
        "Marked · {count}" => Some("已标记 · {count}"),
        "Measured" => Some("已测量"),
        "Media" => Some("媒体"),
        "Move between tiles at this level" => Some("在当前层级的方块之间移动"),
        "Move to trash" | "move to trash" => Some("移到回收站"),
        "Move {count} {noun} to trash" => Some("将 {count} 个{noun}移到回收站"),
        "Nested, go with a parent" => Some("嵌套在父项内"),
        "Next largest sibling" => Some("下一个更大的同级项目"),
        "No drives found. Use v to pick a folder." => {
            Some("未找到磁盘。按 v 选择文件夹。")
        }
        "No mounts listed. Enter a folder path below." => {
            Some("没有可列的挂载点。请在下方输入文件夹路径。")
        }
        "Not counted here" => Some("此处不计"),
        "Nothing is marked. Go back and mark what should go." => {
            Some("没有标记任何项目。返回并标记要删除的内容。")
        }
        "Nothing obviously disposable" => Some("没有明显可清理的内容"),
        "Nothing was scanned" => Some("没有扫描到内容"),
        "Of scan" => Some("占扫描总量"),
        "Open Folder…" => Some("打开文件夹…"),
        "Open Privacy Settings" => Some("打开隐私设置"),
        "Open directory" => Some("打开目录"),
        "Open directory · Enter" => Some("打开目录 · Enter"),
        "Open folder, disk or SSH remote · v" => {
            Some("打开文件夹、磁盘或 SSH 远程 · v")
        }
        "Open location" => Some("打开位置"),
        "Open login link" => Some("打开登录链接"),
        "Open that directory, at any depth" => Some("在任意深度打开该目录"),
        "Other" => Some("其他"),
        "Pan the magnified view" => Some("平移放大后的视图"),
        "Partly unreadable" => Some("部分无法读取"),
        "Point at a tile or select one with the arrows" => {
            Some("指向一个方块，或用方向键选择")
        }
        "Queued" => Some("排队中"),
        "Queued for refresh" => Some("等待刷新"),
        "Quit" => Some("退出"),
        "Quit disktree" => Some("退出 disktree"),
        "Read-only SSH session. Export the selection; nothing is deleted here. Free space is sampled at scan time." => {
            Some(
                "只读 SSH 会话。可导出所选内容；此处不会删除任何东西。可用空间为扫描时的采样值。",
            )
        }
        "Reading parent folder — keep browsing" => {
            Some("正在读取父文件夹 — 可继续浏览")
        }
        "Reading this computer" => Some("正在读取本机"),
        "Recent hosts" => Some("最近的主机"),
        "Reclaimable" => Some("可回收"),
        "Recoverable from the trash until it is emptied. Uses {}." => {
            Some("清空回收站前可恢复。占用 {}。")
        }
        "Refresh failed: {error}" => Some("刷新失败：{error}"),
        "Refresh scan" => Some("刷新扫描"),
        "Refresh scan · r" => Some("刷新扫描 · r"),
        "Refreshing" => Some("刷新中"),
        "Refreshing cache" => Some("正在刷新缓存"),
        "Refreshing {host}" => Some("正在刷新 {host}"),
        "Refreshing · showing the previous scan" => {
            Some("刷新中 · 显示上次扫描结果")
        }
        "Refreshing…" => Some("刷新中…"),
        "Remote identity changed; previous marks were cleared." => {
            Some("远程主机身份已变化；之前的标记已清除。")
        }
        "Remote mounts" => Some("远程挂载点"),
        "Removing" => Some("移除中"),
        "Rescan" | "Scan again" | "rescan" => Some("重新扫描"),
        "Rescanning" => Some("正在重新扫描"),
        "Rescanning on request — keep browsing" => {
            Some("按请求重新扫描 — 可继续浏览")
        }
        "Rescanning {host}" => Some("正在重新扫描 {host}"),
        "Restart as Administrator" => Some("以管理员身份重启"),
        "Review" | "review" => Some("检查"),
        "Review screen" => Some("检查屏幕"),
        "Review the marked list" => Some("检查已标记列表"),
        "Review {count} marked · frees {}…" => {
            Some("检查 {count} 个已标记项目 · 释放 {}…")
        }
        "Run as administrator to read the whole drive from its file table: several times faster than this walk." => {
            Some(
                "以管理员身份运行可直接从磁盘文件表读取整块磁盘：比这种遍历快好几倍。",
            )
        }
        "SSH alias or user@host" => Some("SSH 别名或 user@host"),
        "SSH remote" => Some("SSH 远程"),
        "Save delete script…" => Some("保存删除脚本…"),
        "Save list…" => Some("保存列表…"),
        "Scan" => Some("扫描"),
        "Scan again from the same root" => Some("从同一根目录重新扫描"),
        "Scan another volume" => Some("扫描其他卷"),
        "Scan failed" => Some("扫描失败"),
        "Scan from here · what is below is reused" => {
            Some("从这里开始扫描 · 以下内容会复用")
        }
        "Scan selected root" => Some("扫描所选根目录"),
        "Scanning" => Some("扫描中"),
        "Scanning drive {label} · click to choose another" => {
            Some("正在扫描磁盘 {label} · 点击切换其他磁盘")
        }
        "Scanning {host}" => Some("正在扫描 {host}"),
        "Selection" => Some("选择"),
        "Services" => Some("服务"),
        "Show All" => Some("全部显示"),
        "Show fewer" => Some("收起"),
        "Show in Finder" | "Show it in Finder" => Some("在访达中显示"),
        "Show it in File Explorer" => Some("在文件资源管理器中显示"),
        "Show it in the file manager" => Some("在文件管理器中显示"),
        "Show more" => Some("展开更多"),
        "Show or hide the selection line" => Some("显示或隐藏选择线"),
        "Siblings in {parent_name}" => Some("{parent_name} 中的同级项目"),
        "Size" => Some("大小"),
        "Size, files or age: what areas and colours say" => {
            Some("按大小、文件数或时间：决定面积与颜色表示什么")
        }
        "Space freed" => Some("释放空间"),
        "Space marks the tile you point at" => Some("空格键标记指向的方块"),
        "Stale" => Some("陈旧"),
        "Starting remote scanner" => Some("正在启动远程扫描器"),
        "Stop" => Some("停止"),
        "Stop a scan in progress" => Some("停止正在进行的扫描"),
        "Stop scan · Esc" => Some("停止扫描 · Esc"),
        "Switch…" => Some("切换…"),
        "Synced" => Some("同步"),
        "The scan is from remote SSH host {host} ({}), NOT this computer. All paths below belong to that server. Connect via SSH; verify the host and paths before acting. Free space is a snapshot, not live.\n\n{prompt}" => {
            Some(
                "以下扫描来自远程 SSH 主机 {host}（{}），不是本机。下面的所有路径都属于那台服务器。请通过 SSH 连接，并在操作前核对主机与路径。可用空间是快照，并非实时值。\n\n{prompt}",
            )
        }
        "The treemap is being re-scanned so the numbers on screen match the disk again." => {
            Some("正在重新扫描矩形图，使屏幕上的数字与磁盘再次一致。")
        }
        "The whole disk; click any directory above to widen" => {
            Some("整块磁盘；点击上方任意目录可扩大范围")
        }
        "This computer" => Some("这台电脑"),
        "This frees {}. Deleted files can’t be recovered; move them to the trash if you might need them again." => {
            Some(
                "将释放 {}。删除的文件无法恢复；如果以后可能还需要，请移到回收站。",
            )
        }
        "Toolchains" => Some("工具链"),
        "Totals" => Some("合计"),
        "Type or paste a path · ctrl l" => Some("输入或粘贴路径 · ctrl l"),
        "Type or paste a path · ⌘L" => Some("输入或粘贴路径 · ⌘L"),
        "Type or paste a path; a click beside the trail does too" => {
            Some("输入或粘贴路径；点击面包屑旁的空白也可以")
        }
        "Unmark" => Some("取消标记"),
        "Unmark {} · Space" => Some("取消标记 {} · 空格"),
        "Unmark · Space" => Some("取消标记 · 空格"),
        "Updating" => Some("正在更新"),
        "Updating folders >15m old — keep browsing" => {
            Some("正在更新超过 15 分钟的文件夹 — 可继续浏览")
        }
        "Updating stale cache — keep browsing" => {
            Some("正在更新过期缓存 — 可继续浏览")
        }
        "Updating {host}" => Some("正在更新 {host}"),
        "Uploading remote scanner" => Some("正在上传远程扫描器"),
        "Volume" | "volumes" => Some("卷"),
        "Waiting for Tailscale SSH approval" => Some("等待 Tailscale SSH 批准"),
        "Waiting for Tailscale SSH approval in your browser…" => {
            Some("等待在浏览器中批准 Tailscale SSH…")
        }
        "Waiting for first directory…" => Some("等待第一个目录…"),
        "Waiting for the first indexed entries…" => Some("等待首批索引条目…"),
        "Waiting for the scan" => Some("等待扫描"),
        "What happens" => Some("将执行的操作"),
        "Whole disk" => Some("整块磁盘"),
        "Windows kept {} {noun} unreadable. Run as administrator to read them{faster}." => {
            Some(
                "Windows 使 {} 个{noun}无法读取。以管理员身份运行可读取它们{faster}。",
            )
        }
        "Worth a look" | "worth a look" => Some("值得一看"),
        "XDG trash" => Some("XDG 回收站"),
        "Zoom toward a directory, then go into it" => {
            Some("朝目录方向放大，然后进入")
        }
        "a marked path may have been removed from the tree already" => {
            Some("某个已标记的路径可能已从树中移除")
        }
        "all keys" => Some("全部按键"),
        "asking…" => Some("查询中…"),
        "available" | "free" => Some("可用"),
        "build output" => Some("构建产物"),
        "bytes claimed" => Some("占用字节"),
        "copied a prompt for your agent: {count} {}, {}" => {
            Some("已为你的智能体复制提示词：{0} 项，释放 {2}")
        }
        "copied delete script; previews by default, checks host before deletion" => {
            Some("已复制删除脚本；默认先预览，删除前会核对主机")
        }
        "copy script" => Some("复制脚本"),
        "could not save {}: {error}" => Some("无法保存 {}：{error}"),
        "delete…" => Some("删除…"),
        "depth" => Some("层级"),
        "difference of two u64 readings" => Some("两次 u64 读数的差值"),
        "directories" | "directory" => Some("目录"),
        "disktree · Choose a source" => Some("disktree · 选择来源"),
        "disktree-cli is not installed on {host_name}." => {
            Some("{host_name} 上未安装 disktree-cli。")
        }
        "disktree{} · {}" => Some("disktree{} · {}"),
        "enter commits · esc goes back" => Some("Enter 执行 · Esc 返回"),
        "enter shows only these" => Some("Enter 只显示这些"),
        "entries" | "entry" => Some("条目"),
        "esc clears" => Some("Esc 清除"),
        "filter" => Some("筛选"),
        "give the keyboard back" => Some("把键盘交还"),
        "item" | "items" => Some("项目"),
        "just now" => Some("刚刚"),
        "m trash · p permanent · ! unmark all · s save list · a copy as prompt" => {
            Some(
                "m 回收站 · p 永久删除 · ! 全部取消标记 · s 保存列表 · a 复制为提示词",
            )
        }
        "macOS kept {} {noun} unreadable. Give disktree Full Disk Access, or your terminal if you started it there, then reopen it." => {
            Some(
                "macOS 使 {} 个{noun}无法读取。请在“隐私与安全性”中为 disktree 开启“完全磁盘访问权限”（若从终端启动，则为终端开启），然后重新打开。",
            )
        }
        "mark" | "marks" => Some("标记"),
        "mark something first: space marks the selected tile" => {
            Some("请先标记一些内容：空格键标记选中的方块")
        }
        "mode" => Some("模式"),
        "move" => Some("移动"),
        "no matches" => Some("没有匹配项"),
        "no trash tool found" => Some("未找到回收站工具"),
        "not counted here: {left_out}" => Some("未计入此处：{left_out}"),
        "not readable" => Some("无法读取"),
        "not while restarting as administrator" => {
            Some("以管理员身份重启时不可操作")
        }
        "nothing here matches {needle}" => Some("此处没有匹配 {needle} 的内容"),
        "nothing is marked" => Some("没有标记任何项目"),
        "nothing to copy" => Some("没有可复制的内容"),
        "nothing to save" => Some("没有可保存的内容"),
        "of what is worth a look" => Some("占值得一看的总量"),
        "open" => Some("打开"),
        "package store" => Some("包存储"),
        "path" | "paths" => Some("路径"),
        "regenerable" => Some("可再生"),
        "reinstallable" => Some("可重装"),
        "removal finished" => Some("移除完成"),
        "reset" => Some("重置"),
        "sandbox layers" => Some("沙箱层"),
        "save list" => Some("保存列表"),
        "save script" => Some("保存脚本"),
        "saved {count} {} to {}" => Some("{0} 项已保存到 {2}"),
        "scan cancelled · {} entries · r scans again" => {
            Some("扫描已取消 · {} 项 · 按 r 重新扫描")
        }
        "scan {} entries{elapsed}" => Some("已扫描 {} 项{elapsed}"),
        "searching…" => Some("搜索中…"),
        "snapshots" => Some("快照"),
        "space mark" => Some("空格标记"),
        "space mark · enter open" => Some("空格标记 · Enter 打开"),
        "still not an administrator: {error}" => Some("仍不是管理员：{error}"),
        "stop after the current item" | "stopping after the current item" => {
            Some("当前项目完成后停止")
        }
        "sync history" => Some("同步历史"),
        "temporary" => Some("临时"),
        "the Recycle Bin" | "the Trash" | "trash" => Some("回收站"),
        "the current directory on D" => Some("D 上的当前目录"),
        "the current tile" => Some("当前方块"),
        "the scanned root cannot be removed; open a directory first" => {
            Some("不能删除扫描的根目录；请先打开一个目录")
        }
        "the server" => Some("服务器"),
        "this much comes back" => Some("可回收这么多"),
        "type to filter" => Some("输入以筛选"),
        "unmark all" => Some("全部取消标记"),
        "up" => Some("上一级"),
        "volume freed" => Some("卷已释放"),
        "what could not be removed" => Some("未能移除的项目"),
        "what is eating my disk" => Some("什么吃掉了我的磁盘"),
        "{connected_host} · read-only" => Some("{connected_host} · 只读"),
        "{count} experiment{} untouched" => Some("{0} 个实验目录未动过"),
        "{count} worktree{} · oldest {oldest_days} d" => {
            Some("{0} 个工作树 · 最早 {2} 天")
        }
        "{count} {unit}s ago" => Some("{count} {unit}前"),
        "{elapsed} s" => Some("{elapsed} 秒"),
        "{elapsed} s · {} err" => Some("{elapsed} 秒 · {} 个错误"),
        "{host} · read-only · cached" => Some("{host} · 只读 · 已缓存"),
        "{host}{ver} · read-only · live updating" => {
            Some("{host}{ver} · 只读 · 实时更新")
        }
        "{host}{ver} · read-only · space at scan" => {
            Some("{host}{ver} · 只读 · 可用空间为扫描时的值")
        }
        "{label} · {keys}" => Some("{label} · {keys}"),
        "{message} Restarting drops the marks." => {
            Some("{message} 重启会清除已做的标记。")
        }
        "{tail} > {STALE_DAYS} days" => Some("{tail} > {STALE_DAYS} 天"),
        "{typed} is not a full path: start from /" => {
            Some("{typed} 不是完整路径：请以 / 开头")
        }
        "{} available" => Some("可用 {}"),
        "{} cannot be read" => Some("无法读取 {}"),
        "{} could not be placed" => Some("{} 无法归属"),
        "{} files" => Some("{} 个文件"),
        "{} files · {} dirs · {} direct" => {
            Some("{} 个文件 · {} 个目录 · {} 个直接子项")
        }
        "{} free now · ≈ {} purgeable" => Some("当前可用 {} · 约 {} 可清除"),
        "{} free of {}" => Some("可用 {} / 共 {}"),
        "{} goes with the marked {}; unmark that to keep it" => {
            Some("{} 随已标记的 {} 一起删除；取消标记后者可保留它")
        }
        "{} is no longer on disk" => Some("{} 已不在磁盘上"),
        "{} is not available" => Some("{} 不可用"),
        "{} items" => Some("{} 个项目"),
        "{} marked · {} to free" => Some("已标记 {} 个 · 将释放 {}"),
        "{} match{} · {}" => Some("{0} 个匹配 · {2}"),
        "{} measured" => Some("已测量 {}"),
        "{} more are marked and will be removed too. Unmark them in the treemap." => {
            Some("还有 {} 个已标记项目也会被删除。请在矩形图中取消标记。")
        }
        "{} nested · {} kept back" => Some("{} 个嵌套 · {} 个保留"),
        "{} now covers {} mark{} inside it" => {
            Some("{0} 现已包含其中的 {1} 个标记")
        }
        "{} of {} done" => Some("已完成 {} / {}"),
        "{} on other volumes" => Some("其他卷上有 {}"),
        "{} removed · {} to free" => Some("已移除 {} · 将释放 {}"),
        "{} total" => Some("共 {}"),
        "{} used" => Some("已用 {}"),
        "{} worth a look" => Some("{} 值得一看"),
        "{} {label} of {}" => Some("{0} {1} / 共 {2}"),
        "{} {label} · {} free after removing {}" => {
            Some("{0} {1} · 移除 {3} 后可用 {2}")
        }
        "· cached" => Some("· 已缓存"),
        "· {} files · {} dirs" => Some("· {} 个文件 · {} 个目录"),
        "· {} unreadable" => Some("· {} 个无法读取"),
        "→ {} free" => Some("→ 可用 {}"),
        "⌘-click" => Some("⌘-点击"),
        _ => None,
    }
}
