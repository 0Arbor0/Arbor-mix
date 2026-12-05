# Arbor-mix（NVIDIA）

> **仅限 NVIDIA。** Arbor-mix 专为 **NVIDIA GeForce RTX** 显卡打造：两个发布版 exe
> 都锁定在 DLSS Quality 档，且本项目的一切都在 RTX 显卡上构建与测量。AMD Radeon
> 与 Intel Arc 显卡不受支持，也从未测试。

**Arbor-mix** 是一个兼容层，让你用**自己提供的文件**在 Windows 上原生运行一款 Xbox
Series（GDK）游戏。它是开源 VIctory 家族的 fork（见[致谢](#致谢)），针对
**NVIDIA GeForce RTX** 显卡调优，首要目标只有一个：**稳定的帧率**。这里的每一处
改动都在同一条路线上做了两次以上的 A/B 实测，只有提升超出噪声范围才会保留。

> **本仓库不包含任何游戏文件、代码或资源**，发布版也不附带。你需要自己拥有该游戏
> 的合法副本。Arbor-mix 与 Microsoft/Xbox、NVIDIA、AMD 以及该游戏的开发商或发行商
> 均无关联，也未获其认可。官方下载仅来自本仓库的
> [Releases](https://github.com/0Arbor0/Arbor-mix/releases)。

> **v1.0.1（2026-12-05）已知问题。** 感谢所有测试 Arbor-mix 的朋友。当前版本仍有
> 一些粗糙之处：
>
> - 部分环境在全新缓存下仍会出现画面发黑或着色缺失；
> - “PRELOADING AGAIN” 提示可能声称需要 10–30 分钟，实际约一分钟即可完成；
> - 若运行中 DLSS 失败，游戏会继续运行但不做超分，且不会提示。
>
> 修复会在后续更新中提供。请在 [Issues](https://github.com/0Arbor0/Arbor-mix/issues)
> 中附上游戏日志和截图报告问题（日志位置见
> [issue #1](https://github.com/0Arbor0/Arbor-mix/issues/1)）；每一份报告都有帮助。

## 状态

*截至 2026-12-02。* 在单台 PC 上测量：Ryzen 7 9700X、32 GB 内存、GeForce
RTX 5070 Ti（16 GB）、Windows 11、Series X 配置、2560x1440 输出、DLSS Quality
（约 1706x960 渲染）、关闭帧生成、关闭光线追踪。`Arbor-mix-pw.exe` 一行按
PortWatch Lab 规范（3840x2160 输出、2560x1440 渲染）。

| | 结果 |
| --- | --- |
| 我们的测试路线（过场动画后进入开放世界），解除帧率上限 | 三次运行平均 31.0 fps，无超过 100 ms 的帧，最差帧 91 ms |
| 对比此前的配置（视觉修复与回读池之前），同一路线 | 平均帧率相同（31.0 vs 31.0），超过 50 ms 的帧减少 15% |
| `Arbor-mix-fps.exe`（1440p 输出，解除上限），两次短测 | 38.8 至 39.9 fps |
| `Arbor-mix-pw.exe`，PortWatch Lab 规范 | 保持游戏自身的 30 fps |
| 首次启动 | 在游戏打开前准备管线：约 13 分钟，每个版本一次（耗时主要在第二次启动，见[首次启动](#首次启动你会看到什么)） |

其他显卡与处理器未由我们测量。光线追踪是刻意关闭的：该游戏的光追通道消耗的 CPU
时间超出此构建的余量。

## 下载

[Releases](https://github.com/0Arbor0/Arbor-mix/releases/latest) 中的两个文件均
由本源码构建。任选其一，放到你自己的 `game_scarlett_master.exe` 旁边并启动。运行前
请核对发布页上打印的 SHA-256。

| 文件 | 用途 |
| --- | --- |
| `Arbor-mix-fps.exe` | 游玩：实测配置（1440p 输出、DLSS Quality），解除帧率上限 |
| `Arbor-mix-pw.exe` | PortWatch Lab 测试规范（1440p 渲染、4K 输出、DLSS Quality、无帧生成），帧率由游戏自身决定 |

两者都是**锁定构建**：配置已编译进去，因此 `--set`、`VICTORY_*` 环境变量和 F1
菜单都会被忽略，首次启动的管线预载也无法跳过。这样每次测试运行都是被实测的那个
构建。要修改设置，请从源码构建（见下文）：同一配置此时只是默认值。

## 首次启动：你会看到什么

发布文件会在游戏打开前准备游戏的管线（着色器）。该过程在**控制台窗口**中以带
计数器的文本形式进行。只有预载完成后，游戏窗口才会打开。这既不是卡死也不是黑屏：
**请让它跑完**。

| 启动次数 | 预载 |
| --- | --- |
| 首次（干净安装） | 较短：几分钟 |
| 第二次 | 再次进行，且这次很长：第一次会话期间记录的管线。在 Ryzen 7 9700X 上约 13 分钟，CPU 较弱则更久 |
| 第三次及以后 | 不再预载，直到此构建发布新版本，或游戏记录了大量新管线 |

被中断的预载会在下次启动时从中断处继续。从旧版本更新后，首次启动就是长的那次：
管线已经被记录过了。

- **DLSS 文件，一次即可。** `Arbor-mix-pw.exe get-dlss` 会获取 NVIDIA 的 DLSS
  文件，只需执行一次；在终端中打开该 exe 时它也会自行询问。PortWatch 配置需要
  DLSS，因此需要 NVIDIA GeForce RTX 显卡。
- **最新 Windows 11 上不需要 `get-d3d12`**：其自带的 Direct3D 12 支持 shader
  model 6.8。它只适用于 Windows 10 以及不支持 shader model 6.6 的系统。
- **`Arbor-mix-pw.exe` 始终输出 4K**（场景 1440p，DLSS Quality），即便显示器不是
  4K 也一样。
- **内存。** 在 GeForce RTX 5070 Ti（16 GB）上测量：开放世界中约占用 14.4 GB 显存
  和近 30 GB 内存。8 至 12 GB 显存显卡以及 16 GB 内存的 PC 未测试，很可能不足以
  运行此配置。
- **HDR** 未测试。

## 配置方案

**无需任何设置。** 从源码构建（`victory play`）会以实测时的同一配置启动，无需设置
任何环境变量；如需覆盖，仍可使用 F1 菜单和 `--set NAME=value`（仅源码构建；发布版
exe 会忽略两者）。

| Arbor-mix 中默认开启 | 作用 |
| --- | --- |
| `VICTORY_SUBMIT_SPLIT=1` | 在上一份提交仍在发送时准备下一份提交（移植自上游 #3854） |
| `VICTORY_PORT_CONSTANTS=1`、`VICTORY_PORT_L0=1` | 游戏的常量堆就地放置，其 32 位图形堆作为 CUSTOM 回写 L0 堆放在各自地址 |
| `VICTORY_WINDOWS_BAR_MB=3072`、`VICTORY_CARD_WINDOWS_MB=1024` | 显存写入窗口（Resizable BAR） |
| `VICTORY_FORCE_PRESSURE=1`、`VICTORY_THIN_THREADS=6` | 从启动起就抑制纹理预取；精简列表工作线程 |
| `VICTORY_CARD_AWAKE=1`、`VICTORY_CARD_CPU_HEAP=1`、`VICTORY_PARTIAL_WRITTEN=1`、`VICTORY_PIPELINE_WAIT_MS=25` | 与每次实测运行一致 |
| `VICTORY_EARLY_DEPTH=1` | 像素程序保留主机的 early depth 测试 |
| `VICTORY_READBACK_POOL=1` + 带截止时间的 relay 等待 | 复用回读缓冲区而非每帧新建，relay 不再无限等待（移植自 minivi afe65856b）；A/B：超过 50 ms 的帧减少 28% |
| 光线追踪 | **关闭**（游戏的光追通道消耗太多 CPU）；用环境光估计替代 |

### 叠加的视觉修复

仅包含不产生可测性能代价的修复，且**不含光线追踪**：

- `VICTORY_AMBIENT_SPECULAR=0`：载具不再变成绿色或紫色（每次运行颜色不同），沿用
  上游 0338ec6ce 的决定。
- 此处仍缺失的上游视觉修复，以 `-x` cherry-pick（21 个提交）：prelude 纹理上传
  的彩色图案面、主机 swizzle 与边界采样器模式（#1636）、保持在图像范围内的环境
  光提升（#3044）、可上传的渲染目标 XOR 纹理（#4441）、宽幅非 XOR 纹理逐列
  detile（#4545）、以无符号 texel 进行的模板收集（#4647），以及它们依赖的
  shader/通道修复。
- 热浪效果保持排除（在 DLSS 下会拖影）。随它一起被排除的程序
  02384a60fda6f2d0 重新绘制：帧率相同，超过 50 ms 的帧更少。

### 测量方式

在同一台 PC 上（GeForce RTX 5070 Ti 16 GB、Ryzen 7 9700X、32 GB DDR5-6000），
使用同一存档录制的输入驱动一条自动化开放世界路线，每边 3 次运行、交替进行，每个
新 exe 的首次运行丢弃（着色器预热），关闭帧率上限以暴露 CPU/GPU 瓶颈。与 foxhound
（297f58aee）在同机同路线、其自带发布配置下对比：

| | fps（3 次均值） | 每次运行 >100 ms 帧数 | 每帧 CPU 毫秒（层） |
| --- | --- | --- | --- |
| Arbor-mix | **30.1** | 2.7 | ~20.5 |
| foxhound | 23.8 | 9.3 | ~29.7 |

发布校验（同路线，每边 3 次运行，交替进行），本版本对比不含视觉修复和回读池的
实测配置：

| | fps（3 次均值） | 每次运行 >50 ms 帧数 | 每次运行 >100 ms 帧数 | 最差帧 ms | 每帧 CPU ms |
| --- | --- | --- | --- | --- | --- |
| Arbor-mix v1 | **31.0** | **801** | **0** | **91** | **19.5** |
| 之前的配置 | 31.0 | 940 | 0.33 | 98 | 20.4 |

这些是我们在自己路线上的数据，不是 PortWatch Lab 的结果。正常游玩时游戏自行
限制在 30 fps。

### PortWatch Lab 测试设置

PortWatch Lab 要求 4K 输出、1440p 渲染、DLSS Quality、无帧生成。使用发布版时，
直接用 `Arbor-mix-pw.exe` 即可。从源码运行时，在 F1 菜单中设置：**SERIES X
PICTURE 3840X2160**、**DLSS QUALITY**、**FRAME GENERATION OFF**（或使用
`victory play --res 4k --dlss quality`）。

### 自行构建

参见下文“如何运行”；在本仓库中：

```powershell
git clone https://github.com/0Arbor0/Arbor-mix
cd Arbor-mix
cargo build --release --locked -p victory
```

然后把 `target\release\victory.exe` 放到你自己 dump 的 `game_scarlett_master.exe`
旁边并双击。新 exe 的首次启动会构建管线（游戏会自行重启一次）；只会在首次运行时
出现低帧率。要得到与发布文件相同的锁定构建，请加上 `--features arbor-fps` 或
`--features arbor-pw`；其首次启动会预载管线（在我们的 PC 上约 13 分钟）。

许可证：GPL-3.0-or-later，与上游一致（[LICENSE](LICENSE)）。Arbor-mix 自身的
改动包括本页列出的配置方案、锁定构建和性能移植；其余内容的致谢见[下文](#致谢)。

---

*以下是上游 README（NVIDIA 上的 VIctory）。*

# NVIDIA 上的 VIctory

> **报告问题？** 请附上出错那次运行的**两份**日志。没有日志我们只能猜测。在文件
> 资源管理器地址栏粘贴 `%LOCALAPPDATA%` 即可到达该位置。
>
> 1. **游戏日志**，位于 `%LOCALAPPDATA%\victory\logs\`：最新的
>    `victory-nvidia-play-<日期>-<时间>-<编号>.log`（来自 `victory.exe`）或
>    `victory-nvidia-<日期>-<时间>.log`（来自脚本启动器）。窗口开始时会在
>    `Log: ...` 一行显示其路径。
> 2. **崩溃日志**：`%LOCALAPPDATA%\VIctory\data\7952987A\crashes.log`，以及该次
>    运行若产生的话，`%LOCALAPPDATA%\VIctory\data\7952987A\temp\` 中最新的
>    `victory-<日期>-<时间>-<编号>.crash.log`。
>
> 还请说明显卡型号、Windows 版本（10 或 11）以及使用的发布版本。

## 帧生成：你的显卡支持什么

| 你的显卡 | 帧生成 | 限制 |
| --- | --- | --- |
| GeForce RTX 40 与 RTX 50 | **DLSS 帧生成** | RTX 40 上 2x；超过 2x（最高 6x）需要 RTX 50 |
| GeForce RTX 20 与 RTX 30 | **AMD FSR 3 帧生成**（DLSS 帧生成需要 RTX 40 及以上） | **最多 2x**。DLSS 超分在这些卡上仍可用，因此 Series X 配置没问题 |
| 其他显卡（无 DLSS） | **AMD FSR 3 帧生成** | **最多 2x，仅限 Series S 配置**（F1 菜单，CONSOLE）：没有 DLSS 时，FSR 3 所需的游戏自带超分器只能采用 Series S 尺寸。此处未测试 |

- **每次启动时**，游戏会在画面顶部（前 30 秒）以及控制台窗口中告诉你当前显卡
  运行的是哪一种，以及不支持时的原因。
- **F1 菜单，FRAME GEN TYPE**（源码构建；发布版 exe 不运行帧生成）：AUTO
  （显卡支持时用 DLSS，否则 FSR 3）、DLSS 或 FSR 3（RTX 40/50 上也可选，如果你
  更喜欢）。FRAME GENERATION 开关用于关闭或开启。
- FSR 3 需要 AMD 的 FidelityFX DLL（`amd_fidelityfx_loader_dx12.dll` 和
  `amd_fidelityfx_framegeneration_dx12.dll`，约 30 MB）。它们属于 AMD，不是本
  程序的一部分。在没有 DLSS 帧生成的显卡上（或在 F1 中选择了 FSR 3 时），
  `victory.exe` 首次启动会询问一次是否从 AMD 官方 GitHub（FidelityFX SDK）下载；
  之后可用 `victory.exe get-fsr`，脚本启动器则用 `Get-AMD-FSR.cmd`。每个文件都会
  与此 fork 测试时的副本校验，且只会在 AMD 有效签名下加载。也可使用
  `victory.exe` 旁的 `fidelityfx` 文件夹，或 `VICTORY_FIDELITYFX_DIR`。

## 快速开始：如何运行

**简单方式：一个文件，无需构建**

1. 从[最新发布](https://github.com/0Arbor0/Arbor-mix/releases/latest)下载
   `Arbor-mix-fps.exe`（或 `Arbor-mix-pw.exe`，见[下载](#下载)）。下文提到
   `victory.exe` 时，指的就是你下载的文件。
2. 将它放入**你自己的 dump**（游戏 Xbox Series 构建 v1.0.2.1）文件夹，与
   `game_scarlett_master.exe` 放在一起。
3. 双击运行。Windows 可能提示发布者未知（文件未签名）：点击“更多信息”，然后
   “仍要运行”。

> **发布文件是锁定构建。** 在 `Arbor-mix-fps.exe` 和 `Arbor-mix-pw.exe` 中配置是
> 固定的：本页关于 F1 设置菜单、`--set`、`victory-settings.txt` 和 `VICTORY_*`
> 变量的说明仅适用于源码构建。它们的首次启动会在游戏打开前准备管线（在我们的
> PC 上约 13 分钟，控制台中有进度行）；之后启动会跳过。只有准备完成后游戏窗口
> 才会打开，且耗时主要在第二次启动：见
> [首次启动：你会看到什么](#首次启动你会看到什么)。

- 首次启动会询问一次是否从 NVIDIA 官方 GitHub 下载 NVIDIA 的 DLSS 和帧生成文件
  （约 70 MB）。它们属于 NVIDIA，不是本程序的一部分；选择“否”游戏仍可运行，使用
  自带超分且无帧生成。
- 设置、存档、缓存、日志以及 NVIDIA 和 AMD 的文件都保存在
  `%LOCALAPPDATA%\victory` 下。唯一例外是 Windows 10：其自带的 Direct3D 12 止步
  于 shader model 6.5，而游戏的转换着色器需要 6.6。没有 6.6，游戏会黑屏并在数秒
  内退出。因此那里的首次启动会提示获取 Microsoft 更新的 Direct3D 12 运行时
  （D3D12 Agility SDK，`D3D12Core.dll`，约 22 MB，来自 nuget.org）。它会被放入
  `victory.exe` 旁的 `D3D12` 文件夹。`victory.exe get-d3d12` 可手动完成同样操作。
  文件会对照 Microsoft 签名和已测试的 SHA-256 校验。Windows 11 继续使用其自带
  运行时。已存在的 `D3D12` 文件夹（例如来自某个 repack 或其他指南，1.618、1.620）
  会按其 `D3D12Core.dll` 的版本使用。在 v2026.11.27.6 之前，该版本必须是 1.614，
  否则 Windows 会以 `0x887E0003` 拒绝 Direct3D 12（.4 和 .5 中的修复未生效）。
- C 盘满了？在一次性的命令提示符中设置 `VICTORY_HOME` 到其他文件夹：
  `setx VICTORY_HOME D:\victory`。然后从新窗口启动 victory.exe。设置、存档、
  缓存、日志和下载都会改存到那里而非 `%LOCALAPPDATA%\victory`。要保留现有内容，
  请先把该文件夹的内容移过去。
- 你需要 Windows 10 或 11、32 GB 及以上内存、SSD，以及装有较新驱动的 NVIDIA
  GeForce RTX 显卡。本仓库及其发布版不包含任何游戏文件。
- **支持帧生成的源码构建：每个新版本的首次启动会自行重启一次。** 新的
  `victory.exe` 首次启动约 14 fps，之后恢复正常。因此首次启动会游玩约 20 秒，
  在画面顶部提示，然后重新启动游戏。该版本不会再次发生（标记保存在
  `%LOCALAPPDATA%\victory\warmed`）。
- RTX 20 与 30 显卡可通过 [MFG Unlocker](https://github.com/dashdogy/MFG-Unlocker)
  模组尝试 DLSS 帧生成（非本项目，且未与本 fork 测试，本 fork 仅在 RTX 50 上运行）。
  发布版 exe 不包含它，也不会加载。该选项默认关闭：**F1，MFG UNLOCKER，ON**，
  然后重启。开启后，下次启动会自行从该模组的 GitHub release 下载（v1.7.2，约
  5 MB，对照作者公布的 SHA-256 校验）到 `%LOCALAPPDATA%\victory\mfg-unlocker`，
  之后每次启动都加载。不会重命名或复制任何文件。在 RTX 20 或 30 上首次启动也会
  询问一次（除非输入 y，否则为“否”）。`victory.exe get-mfg` 可手动下载。该模组
  会在 `victory.exe` 旁写入自己的 `RTXMFG-...` 日志和设置，按 Backspace 打开其
  菜单。启动提示会显示 “UNLOCKED BY A MOD”，日志也会记录已加载。若游戏崩溃或
  帧生成失败，请在 F1 中关闭（或向 `%LOCALAPPDATA%\victory\victory-settings.txt`
  添加 `VICTORY_MFG_UNLOCKER=`）。这些卡上受支持的方式是 FSR 3 帧生成（2x）。
  将模组的 `winmm.dll` 副本放在 `victory.exe` 旁也仍然有效。

**在游戏中**

- **F1** 打开设置菜单（方向键选择与修改，Enter 确认）：DLSS、帧生成、帧率上限等。
- **F3** 显示统计面板（帧率、帧生成、绘制调用、GPU 与内存数据）。

**改为自己构建**

安装 [Rust](https://rustup.rs) 以及带“使用 C++ 的桌面开发”的
[Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)，
然后在 PowerShell 中：

```powershell
git clone https://github.com/0Arbor0/Arbor-mix
cd Arbor-mix
.\Get-NVIDIA-DLSS.cmd
powershell -ExecutionPolicy Bypass -File scripts\play-nvidia.ps1 -Exe 'D:\Games\MyDump\game_scarlett_master.exe'
```

最后一行请换成**你的** `game_scarlett_master.exe` 路径。首次启动会构建该层，
需要几分钟。

完整选项、要求与细节见[如何运行](#如何运行)。

这是 VIctory 的 fork——一个兼容层，用**你**提供的文件在 Windows 上原生运行一款
Xbox Series 游戏，并针对 **NVIDIA RTX** 显卡调优。

> **本仓库不包含任何游戏文件、代码或资源。** 你需要自己合法获得的游戏副本。本
> 项目与游戏的开发商或发行商以及 NVIDIA 均无关联，也未获其认可。见
> [docs/asset-policy.md](docs/asset-policy.md)。

## 源于众多项目，也源于逐一运行它们

本仓库并非来自单一出处，它今天所立足的基础是一场漫长比较的终点，而非工作的起点。
数周以来，我们在同一台 NVIDIA PC 上构建、运行并测量了许多项目：Leonida、Marvisak
的 VIctory、[fxceless 的 fork](https://github.com/fxceless/victory-fork)、
[7900 XTX fork](https://github.com/avatarmanz/VIctory-7900XTX)、
[Belobug 的版本](https://github.com/Belobug/VIctory-Belobug-AMD)、
[DexNom 的 VIctory](https://github.com/DexNom/VIctory)、
[CGBJ 的 cool_fox](https://github.com/codec-d/cool_fox)、Kelvaroq 的版本、
Neptune、xcl（同一游戏的另一个层），以及后来的
[foxhound](https://github.com/readmet3xt-lab/foxhound)。对每一个项目，我们都找出
它在 RTX 卡上受阻的原因，修复或绕过，测量结果，并把学到的东西带到下一个。所有
提交到这里的 pull request 都在合并前于同一张卡上构建并运行。没有任何单一项目独自
走到这里，选择运行最好的基础只是那项工作的成果之一。

### 本 fork 带来了什么

不是一处修复，而是一长串：数天的工作，其中许多是通宵达旦，横跨上述每一个代码库，
在同一台 RTX PC 上超过 300 次实测运行，并在下一次构建前把每个故障追到根源。涉及
渲染、速度、画面，以及仅仅能否游玩：

**渲染修复**

- **NVIDIA 上不再跳过绘制。** NVIDIA 将视图堆的上限压到低于游戏所需；每帧数千次
  绘制被丢弃，画面几乎不更新，角色在地点间跳跃。描述符槽池经过重构，直到几乎
  不再丢弃。
- **Series S 上的菜单、加载界面和字幕**（此前为黑屏，界面平面覆盖在游戏之上），
  以及**会动的面部**（其网络以整数形式传递）：移植自 fxceless 的 pull request
  1189 和 927，并使其在这张卡上工作。
- **开场视频不再闪烁**：其帧序错乱的问题已修复。
- **黑色斑块消失**：着色器中一个错误的数值经模糊和超分扩散成面部和空中的斑块，
  现在在写入处就被拦截。
- **发白朦胧的房间得到解释与抑制**：游戏的光线追踪在结构构建器关闭的状态下运行，
  因此每条光线都落空。逐通道分析出哪些通道可以省略而不会让画面充满彩虹噪点。
- **光线追踪结构构建器在 NVIDIA 上运行**，基于 CGBJ 的渲染器：因此被丢弃的绘制
  从每帧数千降到一次。
- **游戏更深处的白屏与黑洞**通过游玩中截取的帧继续追查：每帧数千次绘制因同样的
  结构缺失而被丢弃。

**速度**

- **内存比较移到显卡上**：基准帧率从 11 提升到约 22 fps。
- **设置靠测量而非猜测**：同一场景、一次一个开关，反复运行。
- **基础本身靠测量选定**：同样的房间从 15–17 fps 提升到 26–30 fps，且分辨率更高。
- **30 fps 是游戏自身的帧间隔**，而非层的限制：已找到并解除。

**画面与帧**

- **用 DLSS 替代游戏的超分器**，可选模型与模式。
- **DLSS 帧生成，每个渲染帧最多显示六帧**，可在游玩中切换和修改、无需重启，前提
  是启动时已开启或用 `-FrameGenReady` 准备好（foxhound 的是 2x，启动时设定）。
  按 Streamline 自身计数，确实显示 2、4、6 帧。
- **查明并修复满 12 GB 显卡上帧生成无效果的原因**：现在会合理分配显存，使其有
  足够空间。
- **画面左上的帧率**：每秒渲染帧数，以及开启帧生成时显示的帧数
  （`FPS: 28.4  FG: 170.4`）。

**游玩体验**

- **F1 设置菜单**，每个源码构建都有（发布版 exe 没有）：DLSS、帧生成、帧率上限、
  主机配置、画面尺寸、光照估计和主要速度开关，保存到 `victory-settings.txt` 并在
  下次启动时应用（“SAVE AND RESTART NOW” 会替你完成；标记为 LIVE 的行会立即
  生效）。
- **F3 统计面板**，每个构建都有：帧率与帧时间、帧生成时显示的帧数、绘制调用、
  GPU 与提交线程的忙碌程度、拷贝、内存与显存。菜单也可切换。
- **开阔水面不再有暗块。** 游戏的两个水面光照程序在 32 通道显卡上仅以某种形式
  运行，会让整片海面出现暗块（船周围、沿岸、桥下），并每帧耗费约 15 ms 显卡时间。
  在这些卡上将其排除：第一次乘船时没有暗块，30 fps 而非 25 fps（RTX 5070），水面
  颜色更深更蓝。菜单中的 WATER LIGHT（`VICTORY_WATER_LIGHT=1`）会重新运行它们。
- **一条命令即可游玩**：启动器首次会构建该层并应用菜单保存的设置。
- **`Get-NVIDIA-DLSS.cmd`**：实际加载的八个 NVIDIA 文件，约 70 MB，从 NVIDIA
  263 MB 的发布包中提取，无需下载其余部分。NVIDIA 的许可证不允许仓库携带它们，
  因此它们来自 NVIDIA。

**实测而非假设**

- 所有提交到这里的 pull request 都逐行审阅；涉及游戏的部分在合并前都会在这张卡上
  构建并运行：目前已十个。

这些内容如今各自所在：本 fork 在此代码树中的自有代码是 F1 菜单、每个构建中的统计
面板、水面光照开关、2x 至 6x 的帧生成及其实时切换与内存处理、解除的帧率上限、
帧率显示行、启动器和 NVIDIA 文件获取器。foxhound 一系承载了描述符槽、显卡上的
比较、界面平面以及其自有形式的面部网络。黑色斑块清除、显卡选择器和光追构建器
路径曾存在于父项目的历史中，并随此基础的需要引入。

### 自 2026-11-26 起的基础：foxhound

2026-11-26，本 fork 迁移到
[readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound)
（`02fc18a`，GPL-3.0-or-later）。在同一台 PC 上，它以更高分辨率运行同样房间时
帧率接近本 fork 之前的两倍，因此其代码树成为本仓库的基础，本 fork 自己的补充叠加
其上。foxhound 是什么、如何走到那里，见其自有 README，保留为
[docs/README-foxhound.md](docs/README-foxhound.md)；其测量数据见
[docs/findings.md](docs/findings.md)。

foxhound 带来：

- 原生 2560x1440 的 Series X 配置；
- 通过 NVIDIA Streamline 的 DLSS 超分与 DLSS 帧生成，在游戏运行时加载（构建时
  不需要任何 NVIDIA 文件）；
- 替代游戏光线追踪的间接光照与反射估计，以及更少的场景切换卡顿。

本 fork 在其之上的内容见上文[本 fork 带来了什么](#本-fork-带来了什么)。

## 当前状态

在单台 PC 上测试：Windows 11、Ryzen 7 9800X3D、64 GB 内存、**GeForce RTX 5070
12 GB**；游戏的 Xbox Series 构建 v1.0.2.1、Series X 配置、2560x1440 输出、
DLSS Quality。帧率为该层自身的计数，位于开场房间。

| | |
|---|---|
| 开场房间 | 大多每秒渲染 26–30 帧（每帧 33–38 ms） |
| 帧生成 | 在此基础上 2x 至 6x：按 Streamline 自身计数，每个渲染帧确切显示 2、4、6 帧 |
| 设备丢失、崩溃 | 实测运行中无 |
| 此基础之前（Series S，720p 至 1080p 经 DLSS） | 同样房间每秒 15–17 帧 |

foxhound 自身在 RTX 4070 SUPER 上的测量见其 README。

已知问题：

- **无光线追踪。** 游戏自带的关闭（`VICTORY_BVH_BUILDER=1` 或菜单中的 RAY
  TRACING 可开启：在此基础下很慢且画面异常）。用估计替代间接光照与反射。
- **帧生成需要显卡显存空间。** 该层会按预算用纹理填满显卡；启动时即开启帧生成
  时，启动器会保留五分之一的预算（仅准备时略少），因此少量纹理会较晚加载。在满
  12 GB 显卡上从菜单开启时，仍可能提示内存超出预算；此时会运行，但可能不均。
- **只有游戏窗口获得焦点时才会生成帧**，切换后约一秒才生效。
- **每个新构建的首次运行会卡顿**，因为驱动要编译管线（foxhound 的 README
  *Warming up* 一节说明了如何提前生成）。
- “SAVE AND RESTART NOW” 可能留下没有窗口的旧游戏进程；重启 PC 后消失。
- foxhound 列出的问题（热浪通道被排除、过场动画卡顿）同样适用。

## 如何运行

你需要 Windows 10 或 11（x64）、支持 AVX2 的 CPU、32 GB 及以上内存、SSD、装有
较新驱动的 NVIDIA GeForce RTX 显卡（帧生成需 RTX 40 及以上，并开启硬件加速 GPU
调度；超过 2x 需要 RTX 50）、[Rust](https://rustup.rs)（工具链已固定）、带“使用
C++ 的桌面开发”的 Visual Studio Build Tools，以及**你自己的**游戏 Xbox Series
构建 v1.0.2.1 的 dump（包含 `game_scarlett_master.exe` 的文件夹）。

```powershell
git clone https://github.com/0Arbor0/Arbor-mix
cd Arbor-mix
copy victory.example.toml victory.toml      # 然后把 game_dir 设为你 dump 的文件夹，位于本目录之外
.\Get-NVIDIA-DLSS.cmd                        # 一次：NVIDIA 的 DLSS 与帧生成文件，约 70 MB
scripts\play-nvidia.ps1 -Exe 'D:\Games\MyDump\game_scarlett_master.exe'
```

首次启动会构建该层（几分钟）。`Get-NVIDIA-DLSS.cmd` 会从
[NVIDIA-RTX/Streamline](https://github.com/NVIDIA-RTX/Streamline) 获取 NVIDIA
文件到 `nvidia-sdk\`（已 git 忽略）。它们属于 NVIDIA，受 NVIDIA 许可证约束，许可
证会一并保存；本仓库不携带也不得携带它们。除非你运行该文件，否则不会下载任何
内容；若你已有 Streamline SDK，可用 `VICTORY_STREAMLINE_DIR` 指定其他文件夹。

`scripts\play-nvidia.ps1` 就是本 fork 一直使用的名字下的
`scripts\play-foxhound.ps1`；其选项：

| 选项 | 作用 |
|---|---|
| *（无）* | Series X 配置、2560x1440、DLSS Quality、无帧率上限、帧生成已准备但关闭 |
| `-FrameGen`、`-FrameGenX 4` | 启动时开启帧生成，每个渲染帧显示 2 至 6 帧 |
| `-Dlss off` / `dlaa` / `balanced` / `performance` | 游戏自带超分，或其他 DLSS 模式 |
| `-Fps 60` | 帧率上限（30 是游戏自身的） |
| `-SeriesS` | Series S 配置：内部 1280x720，更快、更柔和 |
| `-Res 1080to1440` / `4k` | 场景 1080p 由游戏超分 / 原生 3840x2160 输出 |
| `-FrameGenReady` | 帧生成已准备但关闭，以便 F1 菜单在游玩中切换（有帧率代价：准备时帧会经过 Streamline 交换链；未准备时，F1 中的修改在下次启动生效） |
| `-FgType auto` / `dlss` / `fsr` | 使用哪种帧生成（见本页顶部）；FSR 3 的 DLL 来自 `VICTORY_FIDELITYFX_DIR`，否则用此处的 `amd-sdk\FidelityFX\bin` |
| `-Build diag` | 诊断构建（更慢；采集、时间线、F3 面板中的录制时间） |
| `-More @{VICTORY_X='1'}` | 添加或覆盖任意开关 |

F1 菜单保存的内容（`victory-settings.txt`）会在每次启动时覆盖上述选项；删除该
文件即可恢复。全屏：启动游戏后，在另一个窗口运行 `.\scripts\fullscreen.ps1`。
日志位于 `%LOCALAPPDATA%\victory\logs`，存档位于 `%LOCALAPPDATA%\victory\data`。

如果菜单可用但加载场景时游戏关闭，见
[Windows 内存疑难排查指南](docs/windows-memory.md)。其中说明了如何在 32 GB 内存
或 8 GB 显存显卡的系统上检查内存。

## 工作原理与研究结果

- [docs/README-foxhound.md](docs/README-foxhound.md)：foxhound 自有的 README
  （手动设置、预热、其开关）。
- [docs/architecture.md](docs/architecture.md)：该层的各个部分。
- [docs/findings.md](docs/findings.md)：选择背后的测量数据。
- [docs/dlss.md](docs/dlss.md)：DLSS 与帧生成。
- [docs/linux-proton.md](docs/linux-proton.md)：在 Linux 上构建以及在 Proton 下
  首次运行（实验性）。
- [docs/fork-ray-tracing.md](docs/fork-ray-tracing.md)：游戏的光线追踪与光照估计。
- [docs/asset-policy.md](docs/asset-policy.md)：本仓库中可以与不可以包含的内容。

## 致谢

这是一棵由他人工作构成的树，顶部只加了一点点。本仓库始于一个单一提交，因此作者
在此致谢而非记录在历史中。Arbor-mix 是一个独立仓库，与下列任何项目均无关联。

- **VIctory-NVIDIA**，作者 trustno1-coder 及其贡献者：Arbor-mix 的直接父项目。
  NVIDIA 路径（DLSS、帧生成、Reflex）、F1 菜单、单文件启动器以及本页描述的大部分
  内容都归功于他们；Arbor-mix 在此基础上增加了实测配置、锁定构建及自身的性能移植。
- **[foxhound](https://github.com/readmet3xt-lab/foxhound)**，作者
  readmet3xt-lab：自 2026-11-26 起 VIctory-NVIDIA 的基础，并经由它：
- **VIctory**，作者 Marvisak 及其贡献者：加载器、运行时服务、Direct3D 12 后端和
  着色器重编译器。
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)**、
  **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**、
  **[codec-d/cool_fox](https://github.com/codec-d/cool_fox)**、
  **[DexNom/VIctory](https://github.com/DexNom/VIctory)**、
  **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)**
  以及 foxhound 的 README 中提到的其他项目。
- 所有向 VIctory-NVIDIA 及上述项目提交 pull request 的人；他们的工作在此代码树中。
- 在 VIctory-NVIDIA 的 discussion #520 中用自有存档测试存档分享（F1 > EXPORT
  SAVE / IMPORT SAVE，源码构建）的：[DueTonight](https://github.com/DueTonight)
  和 [mikan123pro](https://github.com/mikan123pro)。
- NVIDIA Streamline、DLSS 与 Reflex 属 NVIDIA 所有；它们在运行时从你提供的文件夹
  加载。
- 本 fork 的许多代码是用 [Claude Code](https://claude.com/claude-code) 编写的。

## 许可证

GPL-3.0-or-later，与 VIctory 和 foxhound 一致。见 [LICENSE](LICENSE)；唯一不受
覆盖的文件在 [docs/asset-policy.md](docs/asset-policy.md) 中说明。
