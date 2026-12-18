//! Prints the P1 go/no-go figures: `cargo run -p sim`.

use sim::report::{self, Pressure};
use sim::standin::FLAT_9_BAR;

fn main() {
    let (warm_up, shot) = report::warm_up_and_shot();
    let t = report::temperature(&warm_up, &shot);
    println!("PROVISIONAL: plant parameters are placeholders until P3.4 and P4.");
    println!(
        "Warm-up overshoot        {:+.2} °C (target ≤ 1.0)",
        t.overshoot.get()
    );
    println!(
        "Puck, 30 s shot          {:+.2} / {:+.2} °C (target ±0.5)",
        t.shot.low.get(),
        t.shot.high.get()
    );
    let target = FLAT_9_BAR.pressure;
    print_pressure("Shot", report::pressure(&shot, target));
    print_pressure(
        "0 → 9 bar",
        report::pressure(&report::pressure_step(), target),
    );
}

fn print_pressure(name: &str, p: Option<Pressure>) {
    let Some(p) = p else {
        println!("{name}: never reached its pressure");
        return;
    };
    println!(
        "{name:<9} overshoot      {:+.2} bar (target ≤ 0.5)",
        p.overshoot.get()
    );
    println!(
        "{name:<9} steady         {:+.2} / {:+.2} bar (target ±0.2)",
        p.steady.low.get(),
        p.steady.high.get()
    );
}
