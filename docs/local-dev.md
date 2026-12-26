# 本地开发环境搭建

这份说明面向克隆本仓库后，准备在自己的电脑上编译、烧录、查看日志的人。

读完并按步骤做完后，你应能：

1. 用满足本仓库要求的 Rust 工具链编译 `code/esp32h2-sources`。
2. 生成 ESP32-H2 的 RISC-V ELF 固件。
3. 通过 USB 把固件烧录到 Waveshare ESP32-H2-Zero。
4. 在串口监视器里看到程序日志。

课程讲义在 `docs/`。第 01 讲和第 05 讲也会讲工具链与工程结构；这里按**当前仓库里的真实工程**给出可复现的本机步骤。

---

# 一、开始前准备

## 1.1 硬件

| 物品 | 要求 |
|------|------|
| 开发板 | Waveshare ESP32-H2-Zero，或同芯片的 ESP32-H2-Zero-M |
| USB 线 | USB Type-C，必须能传输数据。只供电、不能传数据的线无法烧录 |
| 电脑 | Linux、macOS 或 Windows。建议直接用本机系统，不要用 WSL 烧录 |

开发板通过板载 USB Type-C 连接电脑。ESP32-H2 使用芯片内部的 USB Serial/JTAG，不需要额外的 USB 转串口模块。

USB 口供电电压建议不低于 4.9 V。供电不足时，串口设备可能反复断开、重连。

## 1.2 软件与网络

首次安装工具链、下载 crate、编译固件都需要访问网络。请准备：

- Git
- 能访问 [rustup.rs](https://rustup.rs) 和 [crates.io](https://crates.io)
- 本机 C 编译工具。从源码安装 `espflash` 时需要用到

## 1.3 本仓库当前基线

以下版本来自仓库内工程文件，以及 2026-12-26 对依赖和工具的核对结果。

| 项目 | 当前基线 |
|------|----------|
| 开发板芯片 | ESP32-H2FH4S |
| CPU 架构 | 32 位 RISC-V，指令集 RV32IMAC |
| 固件工程 | `code/esp32h2-sources` |
| 工程生成信息 | `esp-generate` 2.1.0 模板 |
| Rust | stable，且 `rustc` 不低于 1.100.0 |
| 当前 stable | 1.101.0（截至 2026-12-26） |
| Cargo edition | 2024 |
| Target | `riscv32imac-unknown-none-elf` |
| `esp-hal` | 1.3.0 |
| `esp-rtos` | 0.5.0 |
| `espflash` | 不低于 4.7.0 |
| 运行时 | `no_std`、Embassy、`esp-rtos` |
| 默认日志通道 | USB Serial/JTAG，级别 `info` |

`code/esp32h2-sources/Cargo.toml` 写明 `rust-version = "1.100"`。`esp-hal` 1.3.0 的最低 Rust 版本也是 1.100.0。请使用当前 stable，不要使用发行版软件源里的旧版 `rustc`。

ESP32-H2 使用 RISC-V。本仓库的裸机工程用上游 stable Rust 即可，不需要安装面向 Xtensa 芯片的 `espup` 工具链。

---

# 二、获取仓库

```bash
git clone https://github.com/hilerchyn/esp32-h2_rust_os_in_action.git
cd esp32-h2_rust_os_in_action
```

仓库目录：

```text
esp32-h2_rust_os_in_action/
├── docs/                      课程讲义，以及本说明
│   ├── ch01.md … ch15.md
│   ├── ch07_patch.md
│   ├── ch14_patch_01.md
│   └── local-dev.md
└── code/
    └── esp32h2-sources/       当前可编译的 ESP32-H2 固件工程
        ├── Cargo.toml
        ├── Cargo.lock
        ├── rust-toolchain.toml
        ├── build.rs
        ├── .cargo/
        │   ├── config.toml
        │   └── esp-config.toml
        └── src/
            ├── lib.rs
            └── bin/main.rs
```

后续编译和烧录都在 `code/esp32h2-sources` 目录中进行。

---

# 三、安装系统依赖

先安装 Git、下载工具和本机 C 编译环境，再安装 Rust。

## 3.1 Ubuntu / Debian

```bash
sudo apt update
sudo apt install -y git curl build-essential pkg-config
```

如果从源码编译 `espflash` 时提示找不到 `libudev`，再安装：

```bash
sudo apt install -y libudev-dev
```

## 3.2 Fedora

```bash
sudo dnf install -y git curl gcc pkgconf-pkg-config systemd-devel
```

## 3.3 Arch Linux

```bash
sudo pacman -S --needed git curl base-devel pkgconf systemd-libs
```

## 3.4 macOS

先安装 Xcode Command Line Tools：

```bash
xcode-select --install
```

再确认 Git 可用：

```bash
git --version
```

如需后面课程中的 ELF 分析命令，可另外安装 LLVM：

```bash
brew install llvm
```

Homebrew 安装的 LLVM 工具有时不在默认 `PATH` 中。安装完成后按 `brew` 的提示把对应 `bin` 目录加入 `PATH`。

## 3.5 Windows

1. 安装 [Git for Windows](https://git-scm.com/download/win)。
2. 安装 [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)，勾选 **使用 C++ 的桌面开发**。Rust 的 MSVC 工具链和从源码编译 `espflash` 都需要它。
3. 后续命令可在 PowerShell 中执行。

ESP32-H2 的 USB Serial/JTAG 在 Windows 10 / 11 上通常会被识别为 COM 口。如果设备管理器里看不到端口，再到 [微雪 ESP32-H2-Zero 资料页](https://docs.waveshare.net/ESP32-H2-Zero/Resources-And-Documents/) 核对驱动说明。

## 3.6 WSL

WSL 适合阅读代码和编译，不适合给这块板子烧录。

- WSL1 无法使用 `espflash` 访问串口。
- WSL2 通过 USB Serial/JTAG 烧录时，复位会让 USB 设备从 WSL 中断开。

请在 Windows、macOS 或原生 Linux 上完成烧录和日志查看。

---

# 四、安装 Rust

请使用 [rustup](https://rustup.rs) 安装 Rust。通过 `apt`、`dnf`、`brew` 安装的 Rust 经常版本过旧，也无法方便地添加裸机 target。

## 4.1 Linux 和 macOS

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

安装程序询问时选择默认安装。完成后让当前终端加载 Cargo 环境：

```bash
. "$HOME/.cargo/env"
```

也可以关闭终端后重新打开。

## 4.2 Windows

1. 打开 [https://rustup.rs](https://rustup.rs)。
2. 下载并运行 `rustup-init.exe`。
3. 选择默认的 `stable-x86_64-pc-windows-msvc`，或 Apple / Windows on ARM 对应的 MSVC 主机工具链。
4. 安装结束后重新打开 PowerShell。

## 4.3 确认版本

```bash
rustc --version
cargo --version
rustup --version
```

`rustc` 需要达到 1.100.0 或更高。当前 stable 是 1.101.0，输出类似：

```text
rustc 1.101.0 (4fe83d837 2026-12-22)
cargo 1.101.0 (6b5fa4792 2026-12-16)
```

如果版本低于 1.100.0：

```bash
rustup update stable
rustup default stable
```

---

# 五、安装 RISC-V 目标和常用组件

进入固件工程后，`rust-toolchain.toml` 会要求 rustup 使用 stable，并准备 `rust-src` 与 ESP32-H2 所需 target：

```toml
[toolchain]
channel    = "stable"
components = ["rust-src"]
targets    = ["riscv32imac-unknown-none-elf"]
```

因此，第一次在该目录执行 `cargo` 时，rustup 可能会自动下载工具链。也可以先手动装好：

```bash
rustup toolchain install stable --component rust-src --component rustfmt --component clippy
rustup target add riscv32imac-unknown-none-elf --toolchain stable
```

`rustfmt` 和 `clippy` 不是编译所必需的，但本仓库后续会用到。

确认 target：

```bash
rustup target list --installed --toolchain stable
```

列表中应包含：

```text
riscv32imac-unknown-none-elf
```

这个 target 名称需要完整匹配。ESP32-H2 使用带 `A` 扩展的 `imac`。ESP32-C2、ESP32-C3 使用的是 `riscv32imc-unknown-none-elf`，两者不能互换。

进入工程目录后，再看一次当前工具链：

```bash
cd code/esp32h2-sources
rustup show
```

正常情况下，活动工具链会显示为 stable，并且已经列出 RISC-V target。这是因为当前目录的 `rust-toolchain.toml` 覆盖了全局默认工具链。

---

# 六、安装烧录工具 espflash

`espflash` 负责把 ELF 写成 Flash 镜像、下载到开发板，并打开串口监视器。

当前工程模板由 `esp-generate` 2.1.0 生成，该版本要求 `espflash` 不低于 4.7.0。

```bash
cargo install espflash --locked
```

从源码安装 `espflash` 4.7.0 需要 `rustc` 不低于 1.95.0。本仓库本身要求 1.100.0，按前面步骤安装 stable 即可满足。

确认安装结果：

```bash
espflash --version
```

应看到 `espflash 4.7.0` 或更高版本。

如果提示找不到 `espflash`，把 Cargo 的可执行文件目录加入 `PATH`：

- Linux / macOS：`$HOME/.cargo/bin`
- Windows：`%USERPROFILE%\.cargo\bin`

如果编译安装很慢，也可以先安装 [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall)，再下载预编译包：

```bash
cargo binstall espflash
```

本仓库已经包含生成好的工程，日常编译不必安装 `esp-generate`。只有在你想按同样模板新建工程时，才需要：

```bash
cargo install esp-generate --locked
esp-generate --version
```

---

# 七、配置 USB 串口权限

连接开发板后，系统应出现一个串口设备。

| 系统 | 常见设备名 |
|------|------------|
| Linux | `/dev/ttyACM0` |
| macOS | `/dev/cu.usbmodem*` |
| Windows | `COM3`、`COM4` 这类端口 |

设备名会随电脑和接口变化。以实际出现的端口为准。

## 7.1 Linux 权限

多数发行版需要把当前用户加入串口组，否则会出现 `Permission denied`。

Ubuntu、Debian、Fedora 等：

```bash
sudo usermod -a -G dialout "$USER"
```

Arch Linux：

```bash
sudo usermod -a -G uucp "$USER"
```

执行后注销并重新登录。也可以先开一个新的登录会话，再继续后面的烧录步骤。

确认权限：

```bash
ls -l /dev/ttyACM*
```

设备所属组应是你已经加入的串口组，并且该组具有读写权限。

## 7.2 查看端口

先列出端口，再插入开发板，再列一次。新出现的端口就是开发板。

Linux：

```bash
espflash list-ports
ls /dev/ttyACM* /dev/ttyUSB*
```

macOS：

```bash
espflash list-ports
ls /dev/cu.*
```

Windows PowerShell：

```powershell
espflash list-ports
Get-CimInstance Win32_SerialPort | Select-Object DeviceID, Description
```

也可以打开设备管理器，查看“端口 (COM 和 LPT)”。

未连接开发板时，`espflash list-ports` 会报告当前没有识别到已知串口。这是正常现象。

---

# 八、构建本仓库固件

进入工程目录：

```bash
cd code/esp32h2-sources
```

先做一次编译检查：

```bash
cargo check
```

再构建发布版本：

```bash
cargo build --release
```

首次构建会下载 `Cargo.lock` 中记录的依赖，并编译 `esp-hal`、Embassy 等 crate。请保持网络畅通，并保留仓库中的 `Cargo.lock`，这样不同电脑会解析到同一组依赖。

构建成功后，固件 ELF 位于：

```text
target/riscv32imac-unknown-none-elf/release/esp32h2-sources
```

检查文件类型：

```bash
file target/riscv32imac-unknown-none-elf/release/esp32h2-sources
```

正常结果应表明这是 32 位 RISC-V ELF，例如：

```text
ELF 32-bit LSB executable, UCB RISC-V, RVC, soft-float ABI, ...
```

调试构建的输出在：

```text
target/riscv32imac-unknown-none-elf/debug/esp32h2-sources
```

本工程的 `[profile.dev]` 已经打开了体积优化。烧录到板子上运行时，仍建议使用 `--release`。

`.cargo/config.toml` 已经把默认 target 设为 `riscv32imac-unknown-none-elf`，因此在该目录中不必每次都写 `--target`。

---

# 九、连接开发板并烧录

## 9.1 连接

1. 使用能传输数据的 USB Type-C 线连接开发板和电脑。
2. 确认系统出现新的串口。
3. 查询芯片信息：

```bash
espflash board-info
```

如果电脑上同时接着多块串口设备，`espflash` 会列出端口供选择。也可以显式指定：

```bash
espflash board-info --port /dev/ttyACM0
```

把 `/dev/ttyACM0` 换成你电脑上的实际端口。Windows 上对应写成 `COM3` 这类名称。

`board-info` 成功时，应能看到芯片类型为 ESP32-H2，以及 Flash 容量等信息。本开发板标称 Flash 为 4 MB。

## 9.2 烧录当前工程

工程的 `.cargo/config.toml` 已配置 runner：

```toml
runner = "espflash flash --monitor --chip esp32h2"
```

因此可以直接：

```bash
cargo run --release
```

这会先编译发布版固件，再调用 `espflash` 烧录，并打开串口监视器。

也可以分步执行：

```bash
cargo build --release
espflash flash --monitor --chip esp32h2 \
  target/riscv32imac-unknown-none-elf/release/esp32h2-sources
```

烧录完成后，监视器会保持打开。当前示例程序会通过 USB Serial/JTAG 输出日志，内容类似：

```text
INFO - Embassy initialized!
INFO - Hello world!
```

之后大约每秒再输出一次 `Hello world!`。

退出监视器：按 `Ctrl+C`。

只查看已经在运行的程序日志、不再重新烧录时：

```bash
espflash monitor --chip esp32h2
```

日志级别来自 `.cargo/esp-config.toml`：

```toml
[env]
ESP_LOG="info"
```

当前 `src/bin/main.rs` 使用 `esp_log::init_usb!`，日志走 USB Serial/JTAG。如果以后改成 UART0 日志，需要改初始化代码，并确认接线与端口。

## 9.3 无法自动进入下载模式时

Waveshare 说明的手动下载步骤是：

1. 按住 **BOOT**。
2. 按下并松开 **RESET**。
3. 松开 **BOOT**。
4. 重新执行 `espflash board-info` 或烧录命令。

如果下载后再次连接失败，也可以按住 RESET 一秒以上，等待电脑重新识别设备后再试。

---

# 十、日常开发命令

都在 `code/esp32h2-sources` 中执行。

```bash
# 查看当前工具链是否被工程配置接管
rustup show

# 快速检查代码
cargo check

# 构建发布版固件
cargo build --release

# 编译、烧录并查看日志
cargo run --release

# 格式化
cargo fmt

# 静态检查
cargo clippy

# 查看 esp-hal 实际解析到的版本
cargo tree -i esp-hal
```

修改 `src/bin/main.rs` 后，重新执行 `cargo run --release` 即可看到新固件的运行结果。

需要清理构建产物时：

```bash
cargo clean
```

---

# 十一、工程里这些文件分别做什么

| 文件 | 作用 |
|------|------|
| `Cargo.toml` | 包名、edition、最低 Rust 版本、依赖和编译配置 |
| `Cargo.lock` | 锁定依赖解析结果。请提交并保留它 |
| `rust-toolchain.toml` | 指定 stable、`rust-src` 和 RISC-V target |
| `.cargo/config.toml` | 默认 target、链接参数、`espflash` runner、从源码构建 `core` |
| `.cargo/esp-config.toml` | 运行期配置，目前设置 `ESP_LOG=info` |
| `build.rs` | 链接脚本和若干常见链接错误提示 |
| `src/bin/main.rs` | 固件入口。当前初始化 Embassy，并周期性打印 `Hello world!` |
| `src/lib.rs` | `no_std` 库入口 |
| `.clippy.toml` | Clippy 栈大小阈值 |

`.cargo/config.toml` 中有：

```toml
[unstable]
build-std = ["core"]
```

这表示 Cargo 会使用 `rust-src` 为裸机 target 构建 `core`。如果缺少 `rust-src`，构建会失败。按第五节安装组件即可。

请保留生成器写入的链接参数和 `build.rs`。ESP32-H2 的启动、内存布局和镜像格式依赖这些配置，不能直接换成普通 Linux RISC-V 程序的链接脚本。

---

# 十二、可选工具

这些工具不影响第一次编译和烧录，后续课程分析 ELF、反汇编或调试时会用到。

## 12.1 ELF 与反汇编

先安装本机可用的 LLVM 工具。Ubuntu 上常见做法是：

```bash
sudo apt update
sudo apt install -y llvm
```

安装后如果 shell 找不到 `llvm-readelf`，按发行版说明把 LLVM 的 `bin` 目录加入 `PATH`。

常用检查：

```bash
llvm-readelf -h target/riscv32imac-unknown-none-elf/release/esp32h2-sources
llvm-readelf -S target/riscv32imac-unknown-none-elf/release/esp32h2-sources
llvm-nm -n target/riscv32imac-unknown-none-elf/release/esp32h2-sources
llvm-objdump --arch-name=riscv32 -d \
  target/riscv32imac-unknown-none-elf/release/esp32h2-sources
```

如果系统提供的是 Espressif 或发行版的 RISC-V `objdump`，也可以用对应命令查看反汇编。具体可执行文件名以本机安装结果为准。

## 12.2 编辑器

推荐安装带 rust-analyzer 的编辑器，并直接打开 `code/esp32h2-sources`。打开仓库根目录也可以，但 rust-analyzer 需要能找到该子目录中的 `Cargo.toml`。

rust-analyzer 同样需要 `rust-src`。第五节已经安装该组件。

## 12.3 以后新建工程

```bash
esp-generate --chip=esp32h2 my-esp32h2-app
```

新建工程后，仍应核对该工程自己的 `Cargo.toml`、target 和 `espflash` 版本，不要假设它和本仓库当前锁定的依赖完全相同。

---

# 十三、常见问题

## 13.1 `rustc` 版本过低，或提示 edition 2024 / `rust-version` 不满足

本工程使用 edition 2024，并要求 Rust 1.100.0。系统软件源里的 Rust 通常不够新。

处理：

```bash
rustup update stable
rustup default stable
rustc --version
```

然后回到 `code/esp32h2-sources` 重新构建。

## 13.2 找不到 `riscv32imac-unknown-none-elf`

```bash
rustup target add riscv32imac-unknown-none-elf
rustup target list --installed
```

确认安装的是 `imac`，并且当前目录是固件工程，或已经为 stable 工具链添加了该 target。

## 13.3 构建时提示缺少 `core` 源码，或 `rust-src` 相关错误

```bash
rustup component add rust-src --toolchain stable
```

然后重新执行 `cargo build --release`。

## 13.4 找不到 `cargo` 或 `espflash`

重新打开终端，或把 Cargo 可执行目录加入 `PATH` 后重试。

Linux / macOS：

```bash
echo "$HOME/.cargo/bin"
. "$HOME/.cargo/env"
```

## 13.5 Linux 下 `Permission denied`

把用户加入 `dialout` 或 `uucp` 后重新登录。只改权限、不重新登录时，当前 shell 仍可能没有新组身份。

## 13.6 找不到串口，或 `No serial ports could be detected`

按这个顺序检查：

1. USB 线能否传输数据。
2. 开发板是否已经上电。
3. 换一个供电充足的 USB 口。
4. 执行 `espflash list-ports --list-all-ports`。
5. 手动进入下载模式后再检测。

## 13.7 能看到端口，但连接失败

1. 关闭其他正在占用该串口的监视器。
2. 按住 BOOT，按下 RESET，松开 RESET，再松开 BOOT。
3. 重新执行 `espflash board-info`。
4. 如仍失败，按住 RESET 一秒以上，等待电脑重新识别后再试。

## 13.8 串口设备反复断开重连

优先检查 USB 供电。微雪 FAQ 说明，供电电压低于约 4.9 V 时，开发板可能反复掉线。可更换主板 USB 口，或使用供电更稳定的接口。

## 13.9 程序改过 USB 引脚后，开发板从系统中消失

ESP32-H2 的 USB 使用 GPIO26、GPIO27。如果应用程序重新配置了这些引脚，USB Serial/JTAG 会断开。修正程序后，需要手动进入下载模式再烧录。

## 13.10 在 WSL 中无法烧录

改在 Windows 本机、macOS 或原生 Linux 中执行 `espflash`。

## 13.11 依赖下载失败

确认网络能访问 crates.io。本仓库已经提交 `Cargo.lock`，正常构建应使用锁文件，不需要先执行 `cargo update`。

---

# 十四、验收清单

按顺序确认：

- [ ] 已安装 Git，并克隆本仓库
- [ ] `rustc --version` 显示 1.100.0 或更高
- [ ] `rustup target list --installed` 包含 `riscv32imac-unknown-none-elf`
- [ ] 已安装 `rust-src`
- [ ] `espflash --version` 显示 4.7.0 或更高
- [ ] 在 `code/esp32h2-sources` 中 `cargo build --release` 成功
- [ ] 生成的文件是 32 位 RISC-V ELF
- [ ] 插入开发板后，`espflash board-info` 能识别 ESP32-H2
- [ ] `cargo run --release` 能完成烧录
- [ ] 串口监视器能看到 `Embassy initialized!` 和周期性的 `Hello world!`

前 7 项只要求电脑环境正确。后 3 项需要实际连接 ESP32-H2-Zero。

本说明编写时，已在 Linux 上用 `rustc 1.101.0`、`espflash 4.7.0` 完成 `cargo check` 和 `cargo build --release`，并确认产物为 32 位 RISC-V ELF。编写环境没有连接开发板，因此烧录、`board-info` 和串口日志需要在你的电脑和板子上完成最后验收。

---

# 十五、参考资料

- [The Rust on ESP Book：工具链安装](https://docs.espressif.com/projects/rust/book/getting-started/toolchain.html)
- [esp-hal 文档](https://docs.espressif.com/projects/rust/esp-hal/latest/esp32h2/)
- [espflash](https://github.com/esp-rs/espflash)
- [esp-generate](https://github.com/esp-rs/esp-generate)
- [Waveshare ESP32-H2-Zero 产品说明](https://docs.waveshare.net/ESP32-H2-Zero/)
- [Waveshare ESP32-H2-Zero 固件烧录](https://docs.waveshare.net/ESP32-H2-Zero/Firmware-Flashing/)
- [Waveshare ESP32-H2-Zero FAQ](https://docs.waveshare.net/ESP32-H2-Zero/FAQ)
- [ESP32-H2 USB Serial/JTAG 说明](https://docs.espressif.com/projects/esp-idf/en/stable/esp32h2/api-guides/usb-serial-jtag-console.html)
- 本仓库第 01 讲：硬件与首次环境介绍，见 `docs/ch01.md`
- 本仓库第 05 讲：工程搭建与烧录流程，见 `docs/ch05.md`
