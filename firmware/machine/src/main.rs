#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_executor::Spawner;
use panic_probe as _;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let _p = embassy_stm32::init(Default::default());
    defmt::info!("machine: boot");

    // Skeleton until P2.3 (machine firmware runner) adds tasks: park main without busy-spinning, so the
    // executor can sleep the core (WFE) instead of burning cycles.
    core::future::pending::<()>().await;
}
