//! Prints the P1 go/no-go figures: `cargo run -p sim`.

use sim::report;

fn main() {
    let (warm_up, shot) = report::warm_up_and_shot();
    let t = report::temperature(&warm_up, &shot);
    println!("PROVISIONAL: plant parameters are placeholders until P3.4.");
    println!(
        "Warm-up overshoot     {:+.2} °C (target ≤ 1.0)",
        t.overshoot.get()
    );
    println!(
        "Puck, 30 s shot       {:+.2} / {:+.2} °C (target ±0.5)",
        t.shot.low.get(),
        t.shot.high.get()
    );
}
