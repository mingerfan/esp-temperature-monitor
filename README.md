# ESP32-C3 温湿度监测

固件使用 Rust `std` 和 ESP-IDF `v5.5.6`。`Cargo.lock` 锁定了 `esp-idf-svc`、`esp-idf-hal` 和 `esp-idf-sys` 的配套版本。

## 构建

1. 安装 `ldproxy`、`espflash` 和 `rustup`。项目的 `rust-toolchain.toml` 固定了所需的 nightly。ESP32-C3 不需要 Xtensa 工具链。
2. 将 [ESP-IDF v5.5.6](https://github.com/espressif/esp-idf/releases/tag/v5.5.6)（含 Git 子模块）放到 `~/esp/esp-idf-v5.5.6`，在其目录执行 `./install.sh esp32c3`。如果 SDK 在其他位置，可在加载环境前设置 `ESP_IDF_SDK_DIR`。
3. 在项目根目录创建本地的 `.env/config.rs`，定义 `WIFI_SSID`、`WIFI_PASSWORD` 两个 `&str` 常量。仅验证编译时可以留空，不要提交凭据。

```sh
source env.sh
cargo build --locked
```

`env.sh` 加载 SDK 的交叉编译器，FlashDB 的 C 代码也需要它。只有准备好写入设备时才运行 `cargo run`；它会触发烧录。升级已有设备前，先备份 `partitions.csv` 中的 `tsdb` 数据分区。

## 接线

以下是本项目原开发板的旧接线，新版固件沿用。所有模块共地，信号为 3.3 V。断电后按板上的 GPIO 丝印接线，不要按排针序号。GPIO12 在许多 ESP32-C3 板上用于 SPI Flash，GPIO18 可能用于片上 USB；请勿把这套接线直接照搬到其他板型。

| 模块 | 信号 | ESP32-C3 |
| --- | --- | --- |
| DHT22 | VCC / GND | 3V3 / GND |
| DHT22 | DATA | GPIO5 |
| SSD1306 128×64（SPI） | VCC / GND | 3V3 / GND |
| SSD1306 | SCK / SCL / D0 | GPIO2 |
| SSD1306 | MOSI / SDA / D1 | GPIO0 |
| SSD1306 | CS | GPIO18 |
| SSD1306 | DC / A0 | GPIO12 |
| SSD1306 | RES / RST | 保持原接线（固件不控制） |

裸 DHT22 在 DATA 与 3V3 之间加 4.7–10 kΩ 上拉电阻；带板模块若已有上拉，不用重复接。此固件不支持只有 VCC、GND、SCL、SDA 的 I²C OLED。

## 继续升级

同时检查 `Cargo.toml` 的 `esp-idf-svc` 和 `esp-idf-sys` 要求，由 `esp-idf-svc` 带入配套的 `esp-idf-hal`；不要只单独升级 `sys`。在 `.cargo/config.toml` 更新 SDK 版本后，加载对应 SDK，更新 `Cargo.lock`，再做一次 `cargo build --locked` 验证。
