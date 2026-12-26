# 《从零构建 ESP32-H2-Zero：Rust 嵌入式系统开发与硬件深度实践》

本仓库保存课程讲义和当前可编译的 ESP32-H2 固件工程。

课程目标是独立构建一个采用 Rust、`no_std`、`esp-hal` 的嵌入式系统，覆盖传感器采集、事件处理、BLE、IEEE 802.15.4、设备状态管理和低功耗。

硬件平台是 Waveshare ESP32-H2-Zero。芯片为 ESP32-H2，CPU 是 32 位 RISC-V。

## 仓库结构

```text
docs/                     课程讲义
docs/local-dev.md         本地开发环境搭建说明
code/esp32h2-sources/     当前固件工程
```

## 本地开发

第一次在本机编译或烧录前，请按 [本地开发环境搭建](docs/local-dev.md) 安装工具链、配置串口权限，并构建 `code/esp32h2-sources`。

最短路径：

```bash
# 安装 Rust stable、RISC-V target 和 espflash 后：
cd code/esp32h2-sources
cargo build --release
cargo run --release
```

`cargo run --release` 会烧录开发板并打开串口监视器，需要已经连接 ESP32-H2-Zero。

当前工程基线：

| 项目 | 版本或配置 |
|------|------------|
| Rust | stable，不低于 1.100.0 |
| Target | `riscv32imac-unknown-none-elf` |
| `esp-hal` | 1.3.0 |
| `espflash` | 不低于 4.7.0 |
| 日志 | USB Serial/JTAG |

## 课程讲义

| 讲次 | 文档 | 主题 |
|------|------|------|
| 01 | [docs/ch01.md](docs/ch01.md) | 硬件架构与原理图 |
| 02 | [docs/ch02.md](docs/ch02.md) | RISC-V 架构与启动流程 |
| 03 | [docs/ch03.md](docs/ch03.md) | `no_std` / `no_main` |
| 04 | [docs/ch04.md](docs/ch04.md) | Rust 所有权与硬件资源 |
| 05 | [docs/ch05.md](docs/ch05.md) | 环境搭建与首个完整程序 |
| 06 | [docs/ch06.md](docs/ch06.md) | GPIO 输入输出与寄存器 |
| 07 | [docs/ch07.md](docs/ch07.md)、[docs/ch07_patch.md](docs/ch07_patch.md) | WS2812 时序与 RMT |
| 08 | [docs/ch08.md](docs/ch08.md) | 按键、去抖与中断 |
| 09 | [docs/ch09.md](docs/ch09.md) | 时钟系统、PLL 与频率管理 |
| 10 | [docs/ch10.md](docs/ch10.md) | UART 通信 |
| 11 | [docs/ch11.md](docs/ch11.md) | I2C 与传感器 |
| 12 | [docs/ch12.md](docs/ch12.md) | SPI 总线与设备驱动 |
| 13 | [docs/ch13.md](docs/ch13.md) | RISC-V CSR 与内联汇编 |
| 14 | [docs/ch14.md](docs/ch14.md)、[docs/ch14_patch_01.md](docs/ch14_patch_01.md) | 中断与 Trap |
| 15 | [docs/ch15.md](docs/ch15.md) | SRAM、Flash、链接脚本与 ELF |

第 16 至 24 讲的讲义尚未加入本仓库。完整路线见第 01 讲末尾。
