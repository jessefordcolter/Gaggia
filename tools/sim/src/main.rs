//! Prints the P1 go/no-go figures: `cargo run -p sim`.

use control::profile::{DEFAULT, FLAT_9_BAR};
use sim::report::{self, Pressure, TARGET};

fn main() {
    println!("PROVISIONAL: plant parameters are placeholders until P3.4 and P4.");
    for (name, profile) in [("Default", DEFAULT), ("Flat", FLAT_9_BAR)] {
        let (warm_up, shot) = report::warm_up_and_shot(profile);
        let t = report::temperature(&warm_up, &shot);
        println!("{name} profile");
        println!(
            "  Warm-up overshoot      {:+.2} °C (target ≤ 1.0)",
            t.overshoot.get()
        );
        println!(
            "  Puck, 30 s shot        {:+.2} / {:+.2} °C (target ±0.5)",
            t.shot.low.get(),
            t.shot.high.get()
        );
        print_pressure(report::pressure(&shot, TARGET));
    }
    println!("0 → 9 bar step");
    print_pressure(report::pressure(&report::pressure_step(), TARGET));
}

fn print_pressure(p: Option<Pressure>) {
    let Some(p) = p else {
        println!("  Never reached its pressure");
        return;
    };
    println!(
        "  Pressure overshoot     {:+.2} bar (target ≤ 0.5)",
        p.overshoot.get()
    );
    println!(
        "  Pressure steady        {:+.2} / {:+.2} bar (target ±0.2)",
        p.steady.low.get(),
        p.steady.high.get()
    );
}
