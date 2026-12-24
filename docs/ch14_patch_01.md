# 第 14 讲补完：ESP32-H2 中断与 Trap 实战

(补课模式) (14 / 24) (硬件资料已核实)

这次先不进入第 15 讲。上一轮第 14 讲有一个需要纠正的问题：软件中断代码只是 API 使用框架，并不是经过完整工程验证的可烧录程序。因此，本次先补齐硬件核对、GPIO 中断真实调用链和实验工程，不能把尚未通过目标编译的代码记作已完成。

## 一、先核实开发板真实硬件

查阅了 Waveshare 官方资料和原理图。



**Waveshare ESP32-H2-Zero**

芯片：ESP32-H2FH4S

CPU：32-bit RISC-V，最高 96 MHz

SRAM：320 KB

Flash：4 MB [WaveShare Documentation](https://docs.waveshare.com/ESP32-H2-Zero?utm_source=chatgpt.com)[微雪文档](https://dd.waveshare.net/wiki/ESP32-H2-Zero?utm_source=chatgpt.com)


### 本讲实验引脚

原理图确认：

| GPIO | 用途 | 本讲处理 |
|--------|--------|--------|
| GPIO0 | 扩展引脚 | 可选实验 |
| GPIO1 | 扩展引脚 | 可选实验 |
| GPIO5 | MTDI/JTAG 复用 | 外接按键实验候选 |
| GPIO8 | 板载 WS2812 数据 | 不作为按键输入 |
| GPIO9 | BOOT / Strapping | 不建议作为普通按键实验引脚 |
| GPIO10–13 | 扩展引脚 | 可选实验 |
| GPIO22 | 扩展引脚 | 可选实验 |
| GPIO25 | 扩展引脚 | 可选实验 |

原理图还确认 GPIO8 接有板载 WS2812，GPIO9 连接 BOOT 按键。GPIO5 则具有 JTAG MTDI 复用功能。[files.waveshare.com](https://files.waveshare.com/wiki/ESP32-H2-Zero/ESP32-H2-Zero-Schematic.pdf?utm_source=chatgpt.com#page=1)[files.waveshare.com](https://files.waveshare.com/wiki/ESP32-H2-Zero/Esp32-h2_technical_reference_manual_en.pdf?utm_source=chatgpt.com#page=335)

**本讲选择 GPIO5 作为外接按键候选引脚。** 使用前应确认调试器没有占用 JTAG，并核对实际板卡版本。

## 二、修正中断架构认识


esp-hal 1.3.0 的官方文档明确说明：

1. 外设中断不是直接交给 CPU。
2. 中断矩阵将外设中断路由到 CPU 中断。
3. 默认处理程序轮询中断控制器。
4. 分发到对应的外设处理函数。
5. 支持较高优先级中断抢占较低优先级中断。 [RustRust](https://docs.espressif.com/projects/rust/esp-hal/1.3.0/esp32h2/esp_hal/interrupt/index.html?utm_source=chatgpt.com)


这里还要修正一个容易混淆的概念：

**ESP32-H2 的外设中断矩阵与 RISC-V 标准 CLINT/PLIC 不是同一个东西。**

不要把其他 RISC-V 开发板的中断寄存器地址、向量编号和初始化代码直接移植过来。

## 三、真实 GPIO 中断 API

本次采用官方 esp-hal 1.3.0 GPIO 文档中的 API：

- `Io::new`
- `Io::set_interrupt_handler`
- `Input::new`
- `Input::listen`
- `Event::FallingEdge`
- `Input::clear_interrupt`
- `#[esp_hal::handler]`

参考：[esp-hal 1.3.0 Input 完整 API 文档](https://docs.espressif.com/projects/rust/esp-hal/1.3.0/esp32s2/esp_hal/gpio/struct.Input.html?utm_source=chatgpt.com)。

特别注意：`listen()`、`Event` 和 GPIO 自定义中断处理接口属于 `unstable`，必须启用 `unstable` feature。不能把它们误称为稳定 API。[Rust](https://docs.espressif.com/projects/rust/esp-hal/1.3.0/esp32h2/esp_hal/gpio/enum.Event.html?utm_source=chatgpt.com)[Rust](https://docs.espressif.com/projects/rust/esp-hal/1.3.0/esp32h2/esp_hal/gpio/struct.Io.html?utm_source=chatgpt.com)

### 1\. 工程依赖

在已有 ESP32-H2 esp-hal 工程中锁定：

```toml
[dependencies]
esp-hal = {
    version = "=1.3.0",
    features = ["esp32h2", "unstable"]
}

critical-section = "1.2"
```



保留工程原有的运行时、打印和构建配置，并提交 `Cargo.lock`。

### 2\. 中断处理的正确数据流

```plaintext
GPIO5 下降沿
     |
     v
GPIO 中断状态寄存器置位
     |
     v
GPIO 中断处理入口
     |
     v
检查 GPIO 中断状态
     |
     v
清除中断状态
     |
     v
原子计数器 +1
     |
     v
返回主程序
     |
     v
主程序读取计数器
```



这里有两个不同的动作：

- 清除硬件中断状态。
- 记录软件事件。

不能只记录事件却不清除硬件状态，否则可能重复进入中断。

### 3\. 实验代码的核心

下面是中断共享状态的关键实现，作为已有 esp-hal 工程中的 GPIO 中断模块：

```rust
use core::sync::atomic::{
    AtomicU32,
    Ordering,
};

use core::cell::RefCell;
use critical_section::Mutex;

use esp_hal::gpio::{
    Event,
    Input,
    InputConfig,
    Io,
    Pull,
};

static BUTTON: Mutex<RefCell<Option<Input<'static>>>> =
    Mutex::new(RefCell::new(None));

static EVENT_COUNT: AtomicU32 =
    AtomicU32::new(0);

#[esp_hal::handler]
fn gpio_handler() {
    critical_section::with(|cs| {
        let mut slot = BUTTON.borrow_ref_mut(cs);

        if let Some(button) = slot.as_mut() {
            if button.is_interrupt_set() {
                button.clear_interrupt();

                EVENT_COUNT.fetch_add(
                    1,
                    Ordering::Relaxed,
                );
            }
        }
    });
}

fn configure_button(
    peripherals: esp_hal::peripherals::Peripherals,
) {
    let mut io = Io::new(peripherals.IO_MUX);

    io.set_interrupt_handler(gpio_handler);

    let config =
        InputConfig::default().with_pull(Pull::Up);

    let mut button = Input::new(
        peripherals.GPIO5,
        config,
    );

    button.listen(Event::FallingEdge);

    critical_section::with(|cs| {
        BUTTON
            .borrow_ref_mut(cs)
            .replace(button);
    });
}
```



(集成代码，尚未通过本机目标编译)

这里有一个工程细节：`Peripherals` 的所有权应在初始化阶段拆分，不能将整个 `Peripherals` 再移动到 `configure_button`，同时又需要使用其中其他外设。实际工程应将参数改成单独的 `IO_MUX` 和 `GPIO5` 外设单例，并按初始化顺序传入。

另外，`Input<'static>` 的静态存储生命周期必须与实际外设单例的生命周期匹配。不能为了消除编译错误而随意使用 `transmute`。

因此，这段代码展示的是中断处理逻辑，不冒充已经通过完整工程构建的独立 `main.rs`。

## 四、为什么不能在 ISR 中打印？

考虑：

```rust
#[esp_hal::handler]
fn gpio_handler() {
    // 不推荐
    // esp_println::println!("Button pressed");
}
```



串口输出可能涉及：

- 锁；
- 格式化；
- 缓冲区；
- 发送等待。

这些工作可能延长 ISR 执行时间。

推荐只进行：

```rust
EVENT_COUNT.fetch_add(1, Ordering::Relaxed);
```



然后在主循环中读取：

```rust
let count = EVENT_COUNT.load(
    Ordering::Relaxed
);
```



后续我们会将这种模式发展成事件队列，并在第 18 讲结合 Embassy 使用。

## 五、实物实验接线


按键连接：

```plaintext
GPIO5 -------- BUTTON -------- GND
   |
  10K
   |
  3V3
```



也可以使用已经确认配置了内部上拉的 GPIO 输入。

实验时：

1. 烧录程序。
2. 确认按键释放时 GPIO5 为高电平。
3. 按下时 GPIO5 变为低电平。
4. 检查中断状态。
5. 检查事件计数是否增加。
6. 检查松开按键后是否重新可以触发。

注意机械按键存在抖动，一次按压可能产生多个下降沿。本讲先观察原始事件数量，第 19 讲再设计软件消抖驱动。

## 六、底层验证

使用以下命令分析固件：

```bash
riscv32-esp-elf-nm -n firmware.elf
riscv32-esp-elf-objdump -d firmware.elf
riscv32-esp-elf-readelf -S firmware.elf
```



查找：

- Trap 入口；
- 中断分发函数；
- `mret`；
- `csrr`；
- `csrw`；
- 中断处理函数。

不要预设 ELF 中一定存在 `_vector_table` 或某个特定符号。实际符号取决于 esp-hal 版本和链接脚本。

## 七、本讲英文词汇复习

| 单词 | 中文 |
|--------|--------|
| Interrupt Matrix | 中断矩阵 |
| Trap Handler | 异常处理程序 |
| Interrupt Dispatcher | 中断分发器 |
| Interrupt Pending | 中断待处理 |
| Interrupt Clear | 清除中断 |
| Interrupt Mask | 中断屏蔽 |
| Edge Trigger | 边沿触发 |
| Level Trigger | 电平触发 |
| Atomic Counter | 原子计数器 |
| Reentrancy | 可重入性 |
| Preemption | 抢占 |
| Debouncing | 按键消抖 |

## 八、第 14 讲验收记录

**理论与资料核对** (6 项已完成)

勾选状态仅用于本次学习记录；理论核对不代表实物实验已经完成。

## 九、课程进度状态

| 讲次 | 当前记录 |
|--------|--------|
| 01–13 | 已推进，实验结果待逐项确认 |
| 14 | 理论与硬件资料补齐；编译和实物验收待完成 |
| 15 | 暂不开始 |
| 16–24 | 后续课程 |

**下一步仍然是完成第 14 讲的真实目标编译与 GPIO5 按键测试。**

你可以把当前工程的 `Cargo.toml`、`main.rs` 和 `.cargo/config.toml` 发给我。我会以实际工程为基础修正中断代码，逐项核对 esp-hal 1.3.0 API，并以编译结果作为进入第 15 讲的验收依据。

