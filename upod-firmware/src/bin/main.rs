#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use bt_hci::controller::ExternalController;
use esp_hal::{
    clock::CpuClock,
    gpio::{Level, Output, OutputConfig},
    timer::timg::TimerGroup,
};
use esp_wifi::ble::controller::BleConnector;

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};

use log::info;

use esp_backtrace as _;

extern crate alloc;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal_embassy::main]
async fn main(spawner: Spawner) {
    esp_println::logger::init_logger_from_env();
    info!("logger initialized\r");

    // set up HAL (hardware abstraction layer) for peripherals
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);
    info!("HAL initialized\r");

    // set up space for heap
    esp_alloc::heap_allocator!(size: 64 * 1024);
    esp_alloc::heap_allocator!(#[unsafe(link_section = ".dram2_uninit")] size: 64 * 1024);
    info!("heap space allocated\r");

    // initialize embassy executor
    let timer0 = TimerGroup::new(peripherals.TIMG1);
    esp_hal_embassy::init(timer0.timer0);
    info!("embassy executor initialized\r");

    // initialize HAL WIFI layer
    let rng = esp_hal::rng::Rng::new(peripherals.RNG);
    let timer1 = TimerGroup::new(peripherals.TIMG0);
    let wifi_init =
        esp_wifi::init(timer1.timer0, rng).expect("Failed to initialize WIFI/BLE controller\r");
    info!("HAL WIFI layer initialized\r");

    // initialize WIFI controller
    let (mut _wifi_controller, _interfaces) = esp_wifi::wifi::new(&wifi_init, peripherals.WIFI)
        .expect("Failed to initialize WIFI controller");
    info!("WIFI controller initialized\r");

    // initialize BLE controller
    let transport = BleConnector::new(&wifi_init, peripherals.BT);
    let _ble_controller = ExternalController::<_, 20>::new(transport);
    info!("BLE controller initialized\r");

    //TODO: spawn async tasks
    let _ = spawner;

    let _pin1 = Output::new(peripherals.GPIO1, Level::Low, OutputConfig::default());
    let mut pin2 = Output::new(peripherals.GPIO2, Level::High, OutputConfig::default());

    loop {
        pin2.toggle();
        Timer::after(Duration::from_millis(500)).await;
    }
}
