# 《从零构建 ESP32-H2-Zero：Rust 嵌入式系统开发与硬件深度实践》

(第 07 讲补齐与验收) (24 讲课程) (实物实验待验证)

**本次课程进度：承接第 07 讲，不跳过未完成的实验。**

前面已经推进到第 10 讲，但第 07 讲的 WS2812 复位时序及实物烧录还没有验收。因此本次先把第 07 讲的底层实现、完整程序和验证方法补齐，不把尚未进行的硬件实验标记为完成。

## 一、课程进度记录

| 讲次 | 内容 | 当前状态 |
|--------|--------|--------|
| 01–06 | 硬件、RISC-V、Rust 基础、GPIO | 已制作 |
| 07 | WS2812 驱动 | (待实物验收) |
| 08–10 | 中断、时钟、UART | 已制作 |
| 11–24 | I2C 至综合 IoT 项目 | 待推进 |

注意：已制作不代表已经在开发板上验证通过。目前没有收到实际烧录、示波器波形或 LED 运行结果。

## 二、第 07 讲：WS2812 驱动补齐

### 1\. 硬件事实核实

首先确认目标硬件：



**Waveshare ESP32-H2-Zero**

- 主控：ESP32-H2FH4S
- CPU：32-bit RISC-V，最高 96 MHz
- SRAM：320 KB
- Flash：4 MB
- 板载 RGB：WS2812B-0807
- RGB 数据引脚：GPIO8 [微雪文档](https://docs.waveshare.net/ESP32-H2-Zero/?utm_source=chatgpt.com)[Waveshare](https://www.waveshare.net/w/upload/d/d6/ESP32-H2-Zero-Schematic.pdf?utm_source=chatgpt.com)


原理图确认了 WS2812B-0807 的 DI 数据输入与 GPIO8 的连接关系。开发板背面引脚图也将 GPIO8 标记为 LOG。
[Waveshare](https://www.waveshare.net/w/upload/d/d6/ESP32-H2-Zero-Schematic.pdf?utm_source=chatgpt.com)
[Waveshare Docs](https://docs.waveshare.net/assets/files/ESP32-H2-Zero-details-inter-cb0ed656ebc63b6579927811d3310a60.webp?utm_source=chatgpt.com)

这里特别提醒：GPIO8 是板载 RGB 的数据引脚，不要把它当成普通独立 LED 的引脚来测试。

### 2\. WS2812 的通信原理


WS2812 不使用 UART、I2C 或 SPI 协议，而是通过严格控制高低电平持续时间传输数据。

每颗 LED 接收 24 bit 数据：

| 数据 | 高电平 | 低电平 |
|--------|--------|--------|
| 0 | 约 0.35 μs | 约 0.9 μs |
| 1 | 约 0.7 μs | 约 0.55 μs |

数据格式为：

`G7...G0 R7...R0 B7...B0`

每次传输结束后，数据线必须保持低电平足够长的时间，使 LED 锁存颜色。

本实验采用保守的 80 μs 低电平复位时间。

### 3\. 为什么使用 RMT，而不是 GPIO 循环

ESP32-H2 内部提供 RMT 外设，可以通过硬件产生精确的脉冲序列。

两种实现方式的区别：

| 对比 | GPIO 软件模拟 | RMT 硬件 |
|--------|--------|--------|
| 时间精度 | 受 CPU 执行影响 | 硬件定时 |
| CPU 占用 | 较高 | 较低 |
| 中断影响 | 容易造成波形偏差 | 更容易保持稳定 |
| 驱动扩展 | 相对困难 | 适合多种时序协议 |

esp-hal 1.3.0 为 ESP32-H2 提供 RMT API，但该 API 当前标记为 `unstable`，需要显式启用 `unstable` feature。[Rust](https://docs.espressif.com/projects/rust/esp-hal/1.3.0/esp32h2/esp_hal/rmt/index.html?utm_source=chatgpt.com)[GitHub](https://github.com/esp-rs/esp-hal?utm_source=chatgpt.com)

这也是本课程一个重要的工程原则：**不能因为硬件支持某个功能，就认为 HAL 已经提供稳定的 Rust API。**

## 三、Rust 驱动实现

本实验采用：

- Rust stable
- Edition 2024
- `esp-hal = 1.3.0`
- `esp-riscv-rt = 0.16.0`（由相应运行时依赖管理）
- Target：`riscv32imac-unknown-none-elf`

这些版本延续课程已经采用的环境。esp-hal 的不稳定 API 需要单独启用。

### 1\. Cargo.toml

下面是依赖配置示意。将其合并到此前由 `esp-generate` 创建的工程，保留原有的 bootloader、linker 和 target 配置，不要覆盖整个工程配置。

```
[dependencies]
esp-hal = { version = "1.3.0", features = [
    "esp32h2",
    "unstable"
] }

[profile.dev]
opt-level = 2

[profile.release]
opt-level = 2
```



### 2\. main.rs

下面是完整的 RMT 发送逻辑示例。使用 10 MHz RMT 时钟，即每个 tick 为 100 ns。

```

#![no_std]
#![no_main]

use esp_hal::{
    delay::Delay,
    gpio::Level,
    main,
    rmt::{PulseCode, Rmt, RmtConfig, TxConfig},
    time::{Duration, Instant, Rate},
};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    esp_hal::system::software_reset()
}

// WS2812: GRB, MSB first.
// RMT tick = 100 ns.
//
// 0: High 0.3 us, Low 0.9 us
// 1: High 0.7 us, Low 0.5 us
// Reset: Low 80 us

fn encode_rgb(
    buffer: &mut [PulseCode; 25],
    red: u8,
    green: u8,
    blue: u8,
) {
    let grb = [green, red, blue];
    let mut index = 0;

    for byte in grb {
        for bit in (0..8).rev() {
            let one = (byte & (1 << bit)) != 0;

            buffer[index] = if one {
                PulseCode::new(
                    Level::High, 7,
                    Level::Low, 5,
                )
            } else {
                PulseCode::new(
                    Level::High, 3,
                    Level::Low, 9,
                )
            };

            index += 1;
        }
    }

    // 80 us reset interval at 10 MHz.
    buffer[24] = PulseCode::new(
        Level::Low, 800,
        Level::Low, 1,
    );
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(
        esp_hal::Config::default()
    );

    let rmt = Rmt::new(
        peripherals.RMT,
        RmtConfig::default(),
    ).unwrap();

    let tx_config = TxConfig::default()
        .with_tick_rate(Rate::from_mhz(10));

    let mut channel = rmt
        .tx_channel(peripherals.RMT_CH0, tx_config)
        .unwrap()
        .with_pin(peripherals.GPIO8);

    let mut delay = Delay::new();

    let mut symbols = [PulseCode::default(); 25];

    let colors = [
        (255, 0, 0),
        (0, 255, 0),
        (0, 0, 255),
        (255, 255, 255),
        (0, 0, 0),
    ];

    loop {
        for (red, green, blue) in colors {
            encode_rgb(
                &mut symbols,
                red,
                green,
                blue,
            );

            channel.transmit(&symbols).unwrap();

            delay.delay_millis(1000);
        }
    }
}

```



**重要的验证边界：** 这份代码给出了完整的 RMT 编码和发送逻辑，但我没有在当前环境实际执行目标芯片交叉编译或烧录。因此不能声称它已经通过编译。尤其应以锁定的 esp-hal 1.3.0 源码检查 `PulseCode`、`TxChannel` 和 `transmit` 的具体签名，并完成下面的构建检查。

## 四、构建与烧录

### 1\. 检查工具链

```
rustc --version
cargo --version

rustup target list --installed

cargo tree -i esp-hal
```



确认目标：

```
rustup target add riscv32imac-unknown-none-elf
```



### 2\. 编译

```
cargo check
cargo build --release
```



如果编译失败，重点检查：

1. `esp-hal` 是否确实锁定 1.3.0。
2. `esp32h2` feature 是否开启。
3. `unstable` feature 是否开启。
4. RMT channel 和 PulseCode API 是否与示例一致。
5. 工程原有的 linker 和 runtime 配置是否保留。

### 3\. 烧录

沿用工程已经配置的 `espflash` 烧录流程：

```
cargo install espflash
espflash board-info
espflash flash --monitor target/riscv32imac-unknown-none-elf/release/<工程名>
```



如果开发板没有进入下载模式，按住 BOOT，再按 RESET，进入下载模式后重新烧录。

## 五、实物实验与底层验证


### 实验 A：颜色验证

烧录后观察板载 LED：

1. 红色。
2. 绿色。
3. 蓝色。
4. 白色。
5. 熄灭。

如果颜色顺序错误，首先检查 GRB 与 RGB 的顺序，不要立即修改时序。

### 实验 B：逻辑分析仪验证

将逻辑分析仪接至 GPIO8 测试点或对应数据线路，地线接 GND。

重点测量：

| 验证内容 | 目标 |
|--------|--------|
| RMT tick | 100 ns |
| 0 高电平 | 300 ns |
| 0 低电平 | 900 ns |
| 1 高电平 | 700 ns |
| 1 低电平 | 500 ns |
| Reset | 不短于 80 μs |

这里还要注意：不同批次 WS2812B 的时序规格可能存在差异，最终应以该板使用的 WS2812B-0807 数据手册为准。

### 实验 C：GNU 工具链分析

结合此前 GNU ld 的学习，执行：

```
riscv32-esp-elf-readelf -h firmware.elf

riscv32-esp-elf-readelf -S firmware.elf

riscv32-esp-elf-nm -n firmware.elf

riscv32-esp-elf-objdump -d firmware.elf
```



如果你的系统使用的是 `llvm-readelf`、`llvm-nm` 或 `riscv32-unknown-elf-*`，可以使用对应工具替代。

重点观察：

- RMT 驱动代码所在的 `.text`。
- 脉冲数组所在的栈或其他数据区域。
- RMT 外设寄存器的访问路径。
- 发送过程中 CPU 与 RMT 外设的协作关系。

这将为第 15 讲的 ELF 和内存布局分析埋下基础。

## 六、开放练习

1. 修改程序，实现呼吸灯效果。
2. 实现 RGB 三通道独立渐变。
3. 将颜色编码封装为独立的 `Ws2812` 驱动结构体。
4. 将 GPIO 输出与颜色算法分离。
5. 使用逻辑分析仪测量实际波形，计算时序误差。

## 七、验收标准

**第 07 讲验收清单** (/ 项)

请只勾选已经实际完成的项目。当前尚无开发板实测结果。

## 八、本讲英文技术词汇

| English | 中文 |
|--------|--------|
| Pulse Width | 脉冲宽度 |
| Duty Cycle | 占空比 |
| Timing Tolerance | 时序容差 |
| Reset Interval | 复位间隔 |
| Latch | 锁存 |
| Bit Encoding | 位编码 |
| Remote Control Peripheral | 远程控制外设 |
| Transmitter | 发送器 |
| Channel | 通道 |
| Clock Tick | 时钟计数周期 |
| Peripheral RAM | 外设存储器 |
| Blocking Transmission | 阻塞式传输 |

---

## 九、下一讲安排

第 07 讲完成验收后，课程回到原定进度，从第 11 讲继续：

**第 11 讲：I2C 总线与 Rust 驱动实现。**

届时会围绕 ESP32-H2 的 I2C 控制器、SDA/SCL 引脚复用、开漏输出、上拉电阻、START/STOP、ACK/NACK、总线扫描和传感器驱动展开。

同时会开始把此前零散的外设示例整理成可复用的驱动层，为最终的 IoT 传感器节点项目做准备。

**本次课程记录：** 已补充第 07 讲的 RMT 驱动实现、时序编码、烧录流程和底层验收方法；尚未获得实物实验数据，因此暂不宣布第 07 讲通过。

### 官方资料

1. [Waveshare ESP32-H2-Zero 产品文档](https://docs.waveshare.net/ESP32-H2-Zero/)
2. [ESP32-H2-Zero 原理图 PDF](https://www.waveshare.net/w/upload/d/d6/ESP32-H2-Zero-Schematic.pdf)
3. [ESP32-H2 官方资料及 WS2812B 数据手册](https://docs.waveshare.net/ESP32-H2-Zero/Resources-And-Documents/)
4. [esp-hal 1.3.0 ESP32-H2 文档](https://docs.espressif.com/projects/rust/esp-hal/1.3.0/esp32h2/esp_hal/index.html)
5. [esp-hal 1.3.0 RMT API](https://docs.espressif.com/projects/rust/esp-hal/1.3.0/esp32h2/esp_hal/rmt/index.html)
6. [esp-rs/esp-hal 源码仓库](https://github.com/esp-rs/esp-hal)

