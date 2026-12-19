//! Lumped hydraulic model (P1.10 plant model): pump, valves, puck, pressure.
//!
//! # Model
//!
//! One pressure node, the sealed space from the check valve to the solenoid
//! (boiler, hose, tee), with what flows in and out of it (§3.2):
//!
//! ```text
//!  reservoir ─▶ pump ─▶ check valve ─▶ ┌────────┐ ─▶ relief valve ─▶ tank
//!                                      │ boiler │
//!                        expansion ──▶ └────────┘ ─▶ solenoid ─▶ group ─▶ puck
//! ```
//!
//! `dP/dt = (inflow + expansion − relief − group) ÷ compliance`
//!
//! - **Pump:** a gear pump moves a volume per revolution minus a slip
//!   proportional to pressure and to 1/viscosity (V-19 derivation,
//!   `docs/machine/control-design.md`). The motor follows its speed command
//!   as a first-order lag.
//! - **Check valve:** flow only goes forward, and the pump works against the
//!   valve's opening pressure as well.
//! - **Expansion:** the boiler water grows as it heats. Sealed in, it raises
//!   the pressure until the relief valve opens (V-24, D-088 the relief valve
//!   releases expanding water).
//! - **Relief valve:** closed below its set pressure, then flow proportional
//!   to the excess.
//! - **Puck:** Darcy flow, pressure ÷ resistance. The resistance grows while
//!   water fills the space above the puck and soaks into it, then falls as
//!   the coffee dissolves (both by volume passed, not by time).
//! - **Vapour:** the pressure never falls below saturation, because the water
//!   boils. From there, water that leaves makes room for steam (the *steam
//!   space*), and the pressure stays at saturation until water fills that room
//!   again. Dissolved air, which would keep the pressure a little higher, is
//!   left out.
//! - **Steam knob:** passes water while the boiler is full and steam once there
//!   is steam space; the same goes for the group. This **assumes** both outlets
//!   are at the top of the boiler (not checked on the machine). Steam flow is
//!   proportional to gauge pressure, and the heat it takes goes to the boiler
//!   model. Water flashing into steam on its way out is left out.
//!
//! Why this shape: it is the smallest model that has a pressure to control
//! (compliance), a pump whose flow depends on that pressure (slip) and a load
//! that changes during the shot (puck). Alternatives are compared in
//! `docs/machine/control-design.md`.
//!
//! # Integration
//!
//! Explicit Euler in 1 ms substeps. The fastest time constant is compliance ×
//! resistance with the group open and no puck, a few ms: 10 ms steps would
//! oscillate.

use units::{Bar, BarDelta, Celsius, Grams, Millilitres, Millis, MlPerSec, Rpm, Watts};

use crate::saturation::saturation_pressure;

/// Pump fit to the MG300 datasheet curves, p.2 (V-19;
/// `tools/pump_slip.py`): mL per revolution…
pub const PUMP_ML_PER_REV: f32 = 0.359;
/// …less this at any speed, mL/s (129 mL/min)…
pub const PUMP_OFFSET_ML_PER_S: f32 = 129.0 / 60.0;
/// …and less this slip, mL/s per bar (59.5 mL/min per bar) in 20 °C water.
/// Residuals up to ±35 mL/min. P4.6 (flow table) replaces all three.
pub const PUMP_SLIP_ML_PER_S_BAR: f32 = 59.5 / 60.0;
const S_PER_MIN: f64 = 60.0;

/// Dynamic viscosity of water, cP, by °C (IAPWS, as tabulated in the CRC
/// Handbook). The datasheet curves are at 20 °C.
const VISCOSITY: [(f64, f64); 6] = [
    (5.0, 1.519),
    (10.0, 1.306),
    (20.0, 1.002),
    (25.0, 0.890),
    (30.0, 0.797),
    (35.0, 0.719),
];
const CURVE_VISCOSITY: f64 = 1.002;

/// Relative volume growth of water per °C: 3.6 % from 20 °C to 93 °C
/// (D-088), as one average. The real rate is lower when cold and higher when
/// hot.
const EXPANSION_PER_K: f64 = 0.036 / 73.0;

/// Heat that turns 1 g of water into steam, J/g, at 134 °C (steam tables);
/// within 2 % from 120 to 139 °C, the steam targets of L-05.
const LATENT_HEAT_J_PER_G: f64 = 2_163.0;

/// Integration step, 1 ms (see the module docs).
const SUBSTEP_S: f64 = 0.001;

/// Model parameters. No default: see `docs/machine/control-design.md` for
/// where each one will be measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    /// Time constant of the pump speed behind its command.
    pub pump_lag: Millis,
    /// Pressure that opens the check valve (V-25).
    pub check_valve_opens: BarDelta,
    /// Relief valve set pressure (L-03 relief valve).
    pub relief_opens: Bar,
    /// Relief valve flow per bar above its set pressure, mL/s per bar (V-21).
    pub relief_flow_per_bar: f32,
    /// Water the sealed space takes in per bar (hose stretch, trapped air).
    pub compliance_ml_per_bar: f32,
    /// Boiler volume (V-26).
    pub boiler_volume: Millilitres,
    /// Resistance of the solenoid, group and shower screen with no puck,
    /// bar per mL/s.
    pub group_resistance: f32,
    /// Resistance of the open steam knob and wand to water, bar per mL/s.
    pub knob_resistance: f32,
    /// Steam through an open outlet per bar, g/s per bar.
    pub steam_per_bar: f32,
}

/// A coffee puck in the portafilter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Puck {
    /// Water that fills the space above the puck and soaks it.
    pub fill: Millilitres,
    /// Resistance once soaked, bar per mL/s.
    pub fresh_resistance: f32,
    /// Resistance it falls toward as the coffee dissolves, bar per mL/s.
    pub spent_resistance: f32,
    /// Water through the soaked puck for 63 % of that fall.
    pub erosion: Millilitres,
}

/// What acts on the hydraulics during one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drive {
    /// Commanded pump speed.
    pub pump: Rpm,
    /// Solenoid energized: the boiler is open to the group.
    pub solenoid: bool,
    /// Steam knob open.
    pub knob: bool,
    /// Boiler water temperature.
    pub boiler: Celsius,
    /// Reservoir water temperature.
    pub inlet: Celsius,
    /// The reservoir is empty: the pump turns in air and moves no water.
    pub tank_empty: bool,
    /// Water lost through a bad seal.
    pub leak: MlPerSec,
}

/// The model's state. Read it through the accessors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hydraulics {
    speed: f64,
    /// Gauge bar.
    pressure: f64,
    /// Latest flows, mL/s.
    inflow: f64,
    group_flow: f64,
    /// Steam leaving now, g/s.
    steam_flow: f64,
    /// Room the water has left for steam, mL; 0 when full.
    steam_space: f64,
    /// Steam that has left, g.
    steam_used: f64,
    /// Boiler temperature of the previous step, for the expansion.
    boiler: f64,
    puck: Option<Puck>,
    /// Water through the group since the puck was put in, mL.
    poured: f64,
}

impl Hydraulics {
    /// Full, at rest and at atmospheric pressure, with no puck.
    pub fn at(boiler: Celsius) -> Self {
        Self {
            speed: 0.0,
            pressure: 0.0,
            inflow: 0.0,
            group_flow: 0.0,
            steam_flow: 0.0,
            steam_space: 0.0,
            steam_used: 0.0,
            boiler: f64::from(boiler.get()),
            puck: None,
            poured: 0.0,
        }
    }

    /// Locks in a portafilter with a dry puck, or with none.
    pub fn set_puck(&mut self, puck: Option<Puck>) {
        self.puck = puck;
        self.poured = 0.0;
    }

    /// Boiler-side pressure: what the XDB401 reads.
    pub fn pressure(&self) -> Bar {
        Bar::new(narrow(self.pressure))
    }

    /// Pump shaft speed: what the tacho measures.
    pub fn speed(&self) -> Rpm {
        Rpm::new(narrow(self.speed))
    }

    /// Water entering the boiler from the pump.
    pub fn inflow(&self) -> MlPerSec {
        MlPerSec::new(narrow(self.inflow))
    }

    /// Water leaving through the group.
    pub fn group_flow(&self) -> MlPerSec {
        MlPerSec::new(narrow(self.group_flow))
    }

    /// Heat the leaving steam takes from the boiler.
    pub fn steam_heat(&self) -> Watts {
        Watts::new(narrow(self.steam_flow * LATENT_HEAT_J_PER_G))
    }

    /// Room the water has left for steam; 0 when the boiler is full.
    pub fn steam_space(&self) -> Millilitres {
        Millilitres::new(narrow(self.steam_space))
    }

    /// All the steam that has left: the truth behind the machine's estimate.
    pub fn steam_used(&self) -> Grams {
        Grams::new(narrow(self.steam_used))
    }

    /// Water through the group since the puck was last set.
    pub fn poured(&self) -> Millilitres {
        Millilitres::new(narrow(self.poured))
    }

    /// Advances the model by `dt`.
    pub fn step(&mut self, p: &Params, dt: Millis, drive: &Drive) {
        let substeps = dt.as_millis();
        if substeps == 0 {
            return;
        }
        let boiler = f64::from(drive.boiler.get());
        // The temperature change is spread evenly over the step.
        let expansion = f64::from(p.boiler_volume.get()) * EXPANSION_PER_K * (boiler - self.boiler)
            / f64::from(dt.as_secs_f32());
        self.boiler = boiler;
        let slip = f64::from(PUMP_SLIP_ML_PER_S_BAR) * CURVE_VISCOSITY / viscosity(drive.inlet);
        let vapour = f64::from(saturation_pressure(drive.boiler).get());
        for _ in 0..substeps {
            self.substep(p, drive, expansion, slip, vapour);
        }
    }

    fn substep(&mut self, p: &Params, drive: &Drive, expansion: f64, slip: f64, vapour: f64) {
        let lag = (SUBSTEP_S / f64::from(p.pump_lag.as_secs_f32())).min(1.0);
        self.speed += (f64::from(drive.pump.get()) - self.speed) * lag;

        let outlet = self.pressure + f64::from(p.check_valve_opens.get());
        // Never negative: the check valve.
        self.inflow = if drive.tank_empty {
            0.0
        } else {
            (f64::from(PUMP_ML_PER_REV) * self.speed / S_PER_MIN
                - f64::from(PUMP_OFFSET_ML_PER_S)
                - slip * outlet)
                .max(0.0)
        };
        let relief = f64::from(p.relief_flow_per_bar)
            * (self.pressure - f64::from(p.relief_opens.get())).max(0.0);
        // Never negative: air would enter instead of water.
        let push = self.pressure.max(0.0);
        let open = |outlet: bool| if outlet { push } else { 0.0 };
        let full = self.steam_space <= 0.0;
        let mut knob_flow = 0.0;
        (self.group_flow, self.steam_flow) = if full {
            knob_flow = open(drive.knob) / f64::from(p.knob_resistance);
            (open(drive.solenoid) / self.resistance(p), 0.0)
        } else {
            let outlets = open(drive.solenoid) + open(drive.knob);
            (0.0, outlets * f64::from(p.steam_per_bar))
        };

        // 1 g of steam was 1 mL of water.
        let out =
            relief + self.group_flow + knob_flow + self.steam_flow + f64::from(drive.leak.get());
        let net = (self.inflow + expansion - out) * SUBSTEP_S;
        let compliance = f64::from(p.compliance_ml_per_bar);
        if full {
            self.pressure += net / compliance;
            if self.pressure < vapour {
                self.steam_space = (vapour - self.pressure) * compliance;
                self.pressure = vapour;
            }
        } else {
            self.steam_space -= net;
            // Full again: what is left over raises the pressure.
            self.pressure = vapour + (-self.steam_space).max(0.0) / compliance;
            // All the water gone is as empty as it gets.
            self.steam_space = self
                .steam_space
                .clamp(0.0, f64::from(p.boiler_volume.get()));
        }
        self.poured += self.group_flow * SUBSTEP_S;
        self.steam_used += self.steam_flow * SUBSTEP_S;
    }

    /// Group plus puck, bar per mL/s.
    fn resistance(&self, p: &Params) -> f64 {
        let group = f64::from(p.group_resistance);
        let Some(puck) = self.puck else { return group };
        let wide = |x: f32| f64::from(x);
        let (fresh, spent) = (wide(puck.fresh_resistance), wide(puck.spent_resistance));
        let fill = wide(puck.fill.get());
        group
            + if self.poured < fill {
                fresh * self.poured / fill
            } else {
                let through = self.poured - fill;
                spent + (fresh - spent) * libm::exp(-through / wide(puck.erosion.get()))
            }
    }
}

/// Viscosity at `t`, between the table's points; its ends outside them.
fn viscosity(t: Celsius) -> f64 {
    let t = f64::from(t.get());
    let mut previous = VISCOSITY[0];
    for point in VISCOSITY {
        if t <= point.0 {
            let span = point.0 - previous.0;
            if span <= 0.0 {
                return point.1; // At or below the first point.
            }
            return previous.1 + (point.1 - previous.1) * (t - previous.0) / span;
        }
        previous = point;
    }
    previous.1
}

/// Narrows an internal value to the `f32` the rest of the code uses; the
/// precision lost is far below any sensor's.
#[allow(clippy::cast_possible_truncation, reason = "see above")]
fn narrow(x: f64) -> f32 {
    x as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test values only, not the machine's.
    fn params() -> Params {
        Params {
            pump_lag: Millis::from_millis(100),
            check_valve_opens: BarDelta::new(0.2),
            relief_opens: Bar::new(11.0),
            relief_flow_per_bar: 10.0,
            compliance_ml_per_bar: 0.1,
            boiler_volume: Millilitres::new(100.0),
            group_resistance: 0.05,
            knob_resistance: 0.5,
            steam_per_bar: 0.25,
        }
    }

    const PUCK: Puck = Puck {
        fill: Millilitres::new(20.0),
        fresh_resistance: 6.0,
        spent_resistance: 3.0,
        erosion: Millilitres::new(20.0),
    };
    const DT: Millis = Millis::from_millis(10);
    const ROOM: Celsius = Celsius::new(20.0);

    fn drive(rpm: f32, solenoid: bool) -> Drive {
        Drive {
            pump: Rpm::new(rpm),
            solenoid,
            knob: false,
            boiler: ROOM,
            inlet: ROOM,
            tank_empty: false,
            leak: MlPerSec::new(0.0),
        }
    }

    fn run(h: &mut Hydraulics, seconds: u32, d: &Drive) {
        for _ in 0..seconds * 100 {
            h.step(&params(), DT, d);
        }
    }

    #[test]
    fn a_resting_machine_stays_at_atmospheric_pressure() {
        let mut h = Hydraulics::at(ROOM);
        run(&mut h, 60, &drive(0.0, false));
        assert_eq!(h, Hydraulics::at(ROOM));
    }

    #[test]
    fn the_pump_covers_63_percent_of_a_speed_change_in_one_time_constant() {
        let mut h = Hydraulics::at(ROOM);
        for _ in 0..10 {
            h.step(&params(), DT, &drive(1_000.0, false));
        }
        // 1 − 1/e after 100 ms; Euler at 1 ms lands within 0.2 %.
        assert!((h.speed().get() - 632.0).abs() < 3.0, "{h:?}");
    }

    #[test]
    fn a_blocked_pump_settles_at_its_dead_head_pressure() {
        let mut h = Hydraulics::at(ROOM);
        run(&mut h, 20, &drive(1_500.0, false));
        // (0.359 × 1500 − 129) ÷ 59.5 = 6.88 bar, less 0.2 at the check valve.
        assert!((h.pressure().get() - 6.68).abs() < 0.01, "{h:?}");
        assert!(h.inflow().get() < 1e-3);
    }

    #[test]
    fn colder_inlet_water_slips_less_so_the_pump_builds_more_pressure() {
        let mut cold = drive(1_500.0, false);
        cold.inlet = Celsius::new(5.0);
        let (mut a, mut b) = (Hydraulics::at(ROOM), Hydraulics::at(ROOM));
        run(&mut a, 20, &drive(1_500.0, false));
        run(&mut b, 20, &cold);
        // Slip scales with 1/viscosity: 1.519 ÷ 1.002 more dead-head.
        assert!((b.pressure().get() - 10.24).abs() < 0.02, "{b:?}");
        assert!(b.pressure() > a.pressure());
    }

    #[test]
    fn a_pump_on_an_empty_tank_turns_but_moves_no_water() {
        let mut h = Hydraulics::at(ROOM);
        let dry = Drive {
            tank_empty: true,
            ..drive(1_500.0, false)
        };
        run(&mut h, 5, &dry);
        assert!(h.speed().get() > 1_499.0, "{h:?}");
        assert_eq!((h.inflow().get(), h.pressure().get()), (0.0, 0.0));
    }

    #[test]
    fn a_leak_takes_the_pressure_and_then_leaves_room() {
        let mut h = Hydraulics::at(ROOM);
        run(&mut h, 10, &drive(1_500.0, false));
        let leaking = Drive {
            leak: MlPerSec::new(0.1),
            ..drive(0.0, false)
        };
        run(&mut h, 100, &leaking);
        // 10 mL lost, less the 0.1 mL per bar that only took the pressure.
        let space = h.steam_space().get();
        assert!((space - 9.2).abs() < 0.2, "{h:?}");
        assert!(h.pressure() < Bar::new(0.0));
    }

    #[test]
    fn the_check_valve_holds_the_pressure_when_the_pump_stops() {
        let mut h = Hydraulics::at(ROOM);
        run(&mut h, 10, &drive(1_500.0, false));
        let held = h.pressure();
        run(&mut h, 60, &drive(0.0, false));
        assert!((h.pressure() - held).get().abs() < 0.2, "{h:?}");
    }

    #[test]
    fn the_relief_valve_holds_a_blocked_pump_near_its_set_pressure() {
        let mut h = Hydraulics::at(ROOM);
        run(&mut h, 20, &drive(2_800.0, false));
        assert!(h.pressure() > Bar::new(11.0), "{h:?}");
        assert!(h.pressure() < Bar::new(11.6), "{h:?}");
        // All of the pump's flow leaves through the valve.
        let relief = 10.0 * (h.pressure().get() - 11.0);
        assert!((h.inflow().get() - relief).abs() < 0.01, "{h:?}");
    }

    #[test]
    fn heating_a_sealed_boiler_opens_the_relief_valve() {
        let mut h = Hydraulics::at(ROOM);
        let mut d = drive(0.0, false);
        for step in 0..7_300_u16 {
            d.boiler = Celsius::new(20.0 + f32::from(step) * 0.01);
            h.step(&params(), DT, &d);
        }
        // 3.6 mL of expansion into 0.1 mL/bar would be 36 bar without it.
        assert!((h.pressure().get() - 11.0).abs() < 0.02, "{h:?}");
    }

    #[test]
    fn a_cooling_sealed_boiler_falls_to_the_vapour_pressure_and_no_lower() {
        let mut h = Hydraulics::at(Celsius::new(93.0));
        let mut d = drive(0.0, false);
        d.boiler = ROOM;
        run(&mut h, 1, &d);
        assert_eq!(h.pressure(), saturation_pressure(ROOM));
    }

    #[test]
    fn an_open_group_without_a_puck_builds_almost_no_pressure() {
        let mut h = Hydraulics::at(ROOM);
        run(&mut h, 10, &drive(1_500.0, true));
        assert!(h.pressure() < Bar::new(0.5), "{h:?}");
        assert!((h.group_flow() - h.inflow()).get().abs() < 0.01, "{h:?}");
    }

    #[test]
    fn the_pressure_waits_until_the_puck_has_filled() {
        let mut h = Hydraulics::at(ROOM);
        h.set_puck(Some(PUCK));
        let d = drive(2_000.0, true);
        // The pressure at which the pump's flow equals the puck's, at
        // 2000 rpm: (0.359 × 2000 − 129 − 59.5 × 0.2) ÷ 60 = 9.62 mL/s, less
        // 0.99 per bar.
        let balance = |resistance: f32| 9.62 / (1.0 / resistance + 0.99);
        // Past the pump's spin-up, so the pressure follows the resistance:
        // 10 of 20 mL in is half the fresh resistance, plus the group's 0.05.
        for (poured, resistance) in [(10.0, 3.05), (20.0, 6.05)] {
            // At least 2 mL/s flows, so 20 s is plenty.
            for _ in 0..2_000 {
                if h.poured() < Millilitres::new(poured) {
                    h.step(&params(), DT, &d);
                }
            }
            let got = h.pressure().get();
            assert!(
                (got - balance(resistance)).abs() < 0.3,
                "{poured} mL: {got}"
            );
        }
    }

    #[test]
    fn a_soaked_puck_lets_more_water_through_as_it_dissolves() {
        let mut h = Hydraulics::at(ROOM);
        h.set_puck(Some(PUCK));
        let p = params();
        h.poured = 20.0;
        assert!((h.resistance(&p) - 6.05).abs() < 1e-6);
        h.poured = 40.0; // One erosion volume: 63 % of the way to 3.
        assert!((h.resistance(&p) - 4.1536).abs() < 1e-3);
        h.poured = 1_000.0;
        assert!((h.resistance(&p) - 3.05).abs() < 1e-3);
    }

    #[test]
    fn a_new_puck_starts_dry() {
        let mut h = Hydraulics::at(ROOM);
        h.set_puck(Some(PUCK));
        run(&mut h, 10, &drive(2_000.0, true));
        assert!(h.poured() > Millilitres::new(0.0));
        h.set_puck(Some(PUCK));
        assert_eq!(h.poured(), Millilitres::new(0.0));
    }

    #[test]
    fn viscosity_is_read_between_the_table_points_and_held_outside_them() {
        for (t, expected) in [(0.0, 1.519), (5.0, 1.519), (15.0, 1.154), (60.0, 0.719)] {
            let got = viscosity(Celsius::new(t));
            assert!((got - expected).abs() < 1e-9, "{t}: {got}");
        }
    }

    const STEAM: Celsius = Celsius::new(134.0);

    /// Hot, pump off, only the knob open or closed.
    fn steaming(knob: bool) -> Drive {
        Drive {
            boiler: STEAM,
            knob,
            ..drive(0.0, false)
        }
    }

    #[test]
    fn opening_the_knob_of_a_full_hot_boiler_lets_water_out_down_to_steam_pressure() {
        let mut h = Hydraulics::at(STEAM);
        h.pressure = 11.0;
        run(&mut h, 1, &steaming(false));
        assert!(h.pressure() > Bar::new(10.9), "{h:?}");
        assert_eq!(h.steam_space(), Millilitres::new(0.0));
        run(&mut h, 2, &steaming(true));
        assert_eq!(h.pressure(), saturation_pressure(STEAM));
        assert!(h.steam_space() > Millilitres::new(0.0), "{h:?}");
    }

    #[test]
    fn an_open_knob_passes_steam_in_proportion_to_pressure_and_takes_its_heat() {
        let mut h = Hydraulics::at(STEAM);
        run(&mut h, 2, &steaming(true));
        let (used, space) = (h.steam_used(), h.steam_space());
        run(&mut h, 10, &steaming(true));
        let bar = saturation_pressure(STEAM).get();
        // 0.25 g/s per bar for 10 s, and the same volume of water gone.
        let grams = (h.steam_used() - used).get();
        assert!((grams - 2.5 * bar).abs() < 0.01, "{h:?}");
        assert!(((h.steam_space() - space).get() - grams).abs() < 0.01);
        assert!((h.steam_heat().get() - 0.25 * bar * 2_163.0).abs() < 0.5);
    }

    #[test]
    fn a_closed_knob_keeps_the_steam_and_takes_no_heat() {
        let mut h = Hydraulics::at(STEAM);
        run(&mut h, 2, &steaming(true));
        let space = h.steam_space();
        run(&mut h, 10, &steaming(false));
        assert_eq!(h.steam_space(), space);
        assert_eq!(h.steam_heat(), Watts::new(0.0));
    }

    #[test]
    fn pumped_water_fills_the_steam_space_before_the_pressure_rises() {
        let mut h = Hydraulics::at(ROOM);
        h.steam_space = 10.0;
        let d = drive(1_500.0, false);
        h.step(&params(), DT, &d);
        while h.steam_space() > Millilitres::new(0.0) {
            assert_eq!(h.pressure(), saturation_pressure(ROOM), "{h:?}");
            h.step(&params(), DT, &d);
        }
        run(&mut h, 10, &d);
        assert!(h.pressure() > Bar::new(6.0), "{h:?}");
    }
}
