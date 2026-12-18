//! Prints the P1 go/no-go figures: `cargo run -p sim`.

use control::profile::{DEFAULT, FLAT_9_BAR};
use sim::report::{self, Pressure, Steam, TARGET};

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
    print_steam(&report::steam());
}

fn print_steam(s: &Steam) {
    println!("Steam, 2.0 bar");
    println!(
        "  Ready after            {:.0} s",
        s.ready_after.as_secs_f32()
    );
    println!(
        "  Knob open 45 s         {:+.2} / {:+.2} bar (target ≥ -0.3)",
        s.open.low.get(),
        s.open.high.get()
    );
    println!(
        "  Knob closed 15 min     {:+.2} / {:+.2} bar, max {:.1} °C (target ≤ 155)",
        s.closed.low.get(),
        s.closed.high.get(),
        s.hottest.get()
    );
    println!(
        "  Steam used             {:.1} g, estimated {:.1} g",
        s.left.get(),
        s.estimate.get()
    );
    println!(
        "  Counted, knob closed   {:.1} g in 15 min, really 0",
        s.closed_estimate.get()
    );
    println!(
        "  Back to brew, flushing {:.0} s",
        s.back_to_brew.as_secs_f32()
    );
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
