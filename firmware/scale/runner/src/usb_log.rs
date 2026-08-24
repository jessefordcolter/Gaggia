use embassy_nrf::usb::vbus_detect::HardwareVbusDetect;
use embassy_nrf::usb::Driver;

pub const LOG_BUFFER_BYTES: usize = 1024;
pub type UsbDriver = Driver<'static, HardwareVbusDetect>;

#[embassy_executor::task]
pub async fn logger_task(driver: UsbDriver) {
    embassy_usb_logger::run!(LOG_BUFFER_BYTES, log::LevelFilter::Info, driver);
}
