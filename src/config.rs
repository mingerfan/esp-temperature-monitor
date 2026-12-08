//! 外设配置模块
//! 
//! 提供引脚和外设的配置定义和管理器

pub mod pins;
pub mod gpio_manager;

// 重新导出常用类型
pub use gpio_manager::GPIOManager;
pub use pins::PinConfig;

/// 沿用这块开发板的原接线，不作为其他 ESP32-C3 板的接线推荐。
pub const PIN_CONFIG: PinConfig = PinConfig {
    temperature_sensor: 5,
    spi_sck: 2,
    spi_mosi: 0,
    spi_cs: 18,
    spi_dc: 12,
};
