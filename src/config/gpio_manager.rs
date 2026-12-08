//! GPIO 引脚管理器：把每个引脚的所有权移交给唯一的驱动。

use esp_idf_svc::hal::{gpio::AnyIOPin, modem::Modem, peripherals::Peripherals, spi::SPI2};
use thiserror::Error;

use crate::config::pins::{validate_config, PinConfig};

/// 项目还需要的非 GPIO 外设。
pub struct DevicePeripherals {
    pub modem: Modem<'static>,
    pub spi2: SPI2<'static>,
}

/// 已配置且互不冲突的 GPIO 引脚。
pub struct GPIOConfig {
    pub temperature_pin: AnyIOPin<'static>,
    pub spi_sck: AnyIOPin<'static>,
    pub spi_mosi: AnyIOPin<'static>,
    pub spi_cs: AnyIOPin<'static>,
    pub spi_dc: AnyIOPin<'static>,
}

#[derive(Debug, Error)]
pub enum GPIOError {
    #[error("引脚 {0} 已被使用")]
    PinAlreadyUsed(u8),
    #[error("无效的引脚编号: {0}")]
    InvalidPin(u8),
    #[error("GPIO 初始化失败: {0}")]
    GPIOInit(String),
}

pub struct GPIOManager {
    peripherals: DevicePeripherals,
    pins: [Option<AnyIOPin<'static>>; 22],
}

impl GPIOManager {
    pub fn new() -> Result<Self, GPIOError> {
        let Peripherals {
            pins, modem, spi2, ..
        } = Peripherals::take().map_err(|e| GPIOError::GPIOInit(format!("获取外设失败: {e}")))?;
        Ok(Self {
            peripherals: DevicePeripherals { modem, spi2 },
            pins: [
                Some(pins.gpio0.into()),
                Some(pins.gpio1.into()),
                Some(pins.gpio2.into()),
                Some(pins.gpio3.into()),
                Some(pins.gpio4.into()),
                Some(pins.gpio5.into()),
                Some(pins.gpio6.into()),
                Some(pins.gpio7.into()),
                Some(pins.gpio8.into()),
                Some(pins.gpio9.into()),
                Some(pins.gpio10.into()),
                Some(pins.gpio11.into()),
                Some(pins.gpio12.into()),
                Some(pins.gpio13.into()),
                Some(pins.gpio14.into()),
                Some(pins.gpio15.into()),
                Some(pins.gpio16.into()),
                Some(pins.gpio17.into()),
                Some(pins.gpio18.into()),
                Some(pins.gpio19.into()),
                None, // GPIO20 保持不分配，与原配置一致。
                Some(pins.gpio21.into()),
            ],
        })
    }

    pub fn configure(
        mut self,
        config: &PinConfig,
    ) -> Result<(DevicePeripherals, GPIOConfig), GPIOError> {
        validate_config(config).map_err(GPIOError::GPIOInit)?;
        let gpio = GPIOConfig {
            temperature_pin: self.take_gpio(config.temperature_sensor)?,
            spi_sck: self.take_gpio(config.spi_sck)?,
            spi_mosi: self.take_gpio(config.spi_mosi)?,
            spi_cs: self.take_gpio(config.spi_cs)?,
            spi_dc: self.take_gpio(config.spi_dc)?,
        };
        Ok((self.peripherals, gpio))
    }

    pub fn take_gpio(&mut self, pin_num: u8) -> Result<AnyIOPin<'static>, GPIOError> {
        self.pins
            .get_mut(usize::from(pin_num))
            .filter(|_| pin_num != 20)
            .ok_or(GPIOError::InvalidPin(pin_num))?
            .take()
            .ok_or(GPIOError::PinAlreadyUsed(pin_num))
    }
}
