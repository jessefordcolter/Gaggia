//! Lumped boiler thermal model (P1.10 plant model).
//!
//! # Model
//!
//! Three bodies, each at one temperature, joined by thermal conductances:
//!
//! ```text
//!   heater ─▶ element ─G_eb─▶ boiler water + aluminium ─G_bg─▶ group
//!                                 │                          │
//!                               G_ba                        G_ga
//!                                 ▼                          ▼
//!                              ambient                    ambient
//! ```
//!
//! - **Element:** the heating element has its own heat capacity, so the
//!   boiler keeps warming after the SSR opens (the overshoot P1.5 temperature controller fights).
//! - **Boiler:** water and aluminium together. Water pumped through
//!   replaces boiler water with inlet water, removing
//!   `flow × c_water × (T_boiler − T_inlet)`.
//!   Steam that leaves takes its latent heat ([`crate::hydraulics`]).
//! - **Group:** the brew head, heated by the boiler and losing to air.
//! - **Two sensor nodes with lag:** the boiler TC follows the boiler, the
//!   bead TC follows the group, each as a first-order lag (thermal contact
//!   and the probe's own mass).
//!
//! Why this shape: it is the smallest model that shows the three effects
//! the controllers must handle (heater lag, group lag behind the boiler,
//! cooling by flow), each with one parameter to fit.
//!
//! # Parameters
//!
//! [`Params`] has no default. Every value is fitted from the P3.1 (sensor install)/P3.2 (stock logging) logs
//! (cold warm-up, idle cycling, shots, bead TC on the group: D-070 stock baseline) and
//! documented in `docs/machine/control-design.md` with what was measured
//! and how to re-derive it (§4.2). Until then only tests construct one.
//!
//! # Integration
//!
//! Explicit Euler. Stable while `dt` is well below every body's time
//! constant `C / ΣG` and every sensor lag; at a 10 ms control step that
//! holds for any plausible boiler (time constants of seconds and up).
//!
//! The state is `f64`. Near equilibrium a 10 ms step changes a temperature
//! by less than half an `f32` ulp (≈ 2 µ°C at 40 °C), so an `f32` state
//! stops moving short of the true steady state (found while testing:
//! 0.2 °C short). `f64` is software-emulated on the Cortex-M4F, which only
//! the `sim` build pays.

use units::{Celsius, JoulesPerKelvin, Millis, MlPerSec, Watts, WattsPerKelvin};

/// Volumetric heat capacity of water, J/(mL·K): 4.18 J/(g·K) × ≈ 1 g/mL.
/// Physical property (CRC Handbook); between 20 °C and 95 °C it varies by
/// under 1 % in the product (density falls as specific heat rises), well
/// inside the model's fit error.
const WATER_HEAT_PER_ML_K: f64 = 4.18;

/// Model parameters. Fitted from logs (see the module docs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    /// Heating element heat capacity.
    pub element: JoulesPerKelvin,
    /// Boiler water and aluminium together.
    pub boiler: JoulesPerKelvin,
    /// Group head.
    pub group: JoulesPerKelvin,
    /// Element → boiler.
    pub element_to_boiler: WattsPerKelvin,
    /// Boiler → group.
    pub boiler_to_group: WattsPerKelvin,
    /// Boiler → ambient air.
    pub boiler_to_ambient: WattsPerKelvin,
    /// Group → ambient air.
    pub group_to_ambient: WattsPerKelvin,
    /// Boiler TC time constant.
    pub boiler_tc_lag: Millis,
    /// Bead TC time constant.
    pub bead_tc_lag: Millis,
}

/// What acts on the boiler during one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drive {
    /// Heater power delivered (0 when the SSR is off).
    pub heater: Watts,
    /// Water pumped through the boiler.
    pub flow: MlPerSec,
    /// Temperature of the water coming in (the reservoir).
    pub inlet: Celsius,
    /// Room temperature.
    pub ambient: Celsius,
    /// Heat taken by steam leaving the boiler.
    pub steam: Watts,
}

/// The model's state, °C. Read it through the accessors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Boiler {
    element: f64,
    boiler: f64,
    group: f64,
    boiler_tc: f64,
    bead_tc: f64,
}

impl Boiler {
    /// A machine that has stood long enough to be at room temperature.
    pub fn at(ambient: Celsius) -> Self {
        let t = f64::from(ambient.get());
        Self {
            element: t,
            boiler: t,
            group: t,
            boiler_tc: t,
            bead_tc: t,
        }
    }

    /// Boiler water and aluminium.
    pub fn boiler(&self) -> Celsius {
        celsius(self.boiler)
    }

    /// Group head.
    pub fn group(&self) -> Celsius {
        celsius(self.group)
    }

    /// What the boiler TC reads.
    pub fn boiler_tc(&self) -> Celsius {
        celsius(self.boiler_tc)
    }

    /// What the bead TC on the group reads.
    pub fn bead_tc(&self) -> Celsius {
        celsius(self.bead_tc)
    }

    /// Advances the model by `dt`.
    pub fn step(&mut self, p: &Params, dt: Millis, drive: &Drive) {
        let wide = |x: f32| f64::from(x);
        let dt_s = wide(dt.as_secs_f32());
        let (e, b, g) = (self.element, self.boiler, self.group);
        let ambient = wide(drive.ambient.get());

        // Heat flows this step, W.
        let into_boiler = wide(p.element_to_boiler.get()) * (e - b);
        let into_group = wide(p.boiler_to_group.get()) * (b - g);
        let boiler_loss = wide(p.boiler_to_ambient.get()) * (b - ambient);
        let group_loss = wide(p.group_to_ambient.get()) * (g - ambient);
        let flow_loss =
            wide(drive.flow.get()) * WATER_HEAT_PER_ML_K * (b - wide(drive.inlet.get()));
        let steam_loss = wide(drive.steam.get());

        self.element += (wide(drive.heater.get()) - into_boiler) / wide(p.element.get()) * dt_s;
        self.boiler += (into_boiler - into_group - boiler_loss - flow_loss - steam_loss)
            / wide(p.boiler.get())
            * dt_s;
        self.group += (into_group - group_loss) / wide(p.group.get()) * dt_s;
        self.boiler_tc = lag(self.boiler_tc, self.boiler, p.boiler_tc_lag, dt);
        self.bead_tc = lag(self.bead_tc, self.group, p.bead_tc_lag, dt);
    }
}

/// Narrows an internal temperature to the `f32` reading type used
/// everywhere else; the precision lost is far below any sensor's.
#[allow(clippy::cast_possible_truncation, reason = "see above")]
fn celsius(t: f64) -> Celsius {
    Celsius::new(t as f32)
}

/// One Euler step of a first-order lag: `reading` moves toward `actual`
/// with time constant `tau`. A zero `tau` (no lag) jumps straight there.
fn lag(reading: f64, actual: f64, tau: Millis, dt: Millis) -> f64 {
    if tau.as_millis() == 0 {
        return actual;
    }
    // Capped at 1 so a step longer than tau lands on `actual` instead of
    // overshooting it.
    let fraction = (f64::from(dt.as_secs_f32()) / f64::from(tau.as_secs_f32())).min(1.0);
    reading + (actual - reading) * fraction
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test values only, sized like a small espresso boiler so the
    /// integration is exercised at realistic rates. Not the machine's
    /// parameters (those come from P3 logs).
    fn params() -> Params {
        Params {
            element: JoulesPerKelvin::new(150.0),
            boiler: JoulesPerKelvin::new(800.0),
            group: JoulesPerKelvin::new(900.0),
            element_to_boiler: WattsPerKelvin::new(40.0),
            boiler_to_group: WattsPerKelvin::new(1.5),
            boiler_to_ambient: WattsPerKelvin::new(0.5),
            group_to_ambient: WattsPerKelvin::new(1.0),
            boiler_tc_lag: Millis::from_millis(3_000),
            bead_tc_lag: Millis::from_millis(10_000),
        }
    }

    const DT: Millis = Millis::from_millis(10);
    const ROOM: Celsius = Celsius::new(20.0);

    fn drive(heater: f32, flow: f32) -> Drive {
        Drive {
            heater: Watts::new(heater),
            flow: MlPerSec::new(flow),
            inlet: ROOM,
            ambient: ROOM,
            steam: Watts::new(0.0),
        }
    }

    fn run(m: &mut Boiler, p: &Params, seconds: u32, d: &Drive) {
        for _ in 0..seconds * 100 {
            m.step(p, DT, d);
        }
    }

    #[test]
    fn a_cold_machine_with_the_heater_off_stays_at_room_temperature() {
        let mut m = Boiler::at(ROOM);
        run(&mut m, &params(), 60, &drive(0.0, 0.0));
        assert_eq!(m, Boiler::at(ROOM));
    }

    #[test]
    fn heater_energy_all_ends_up_in_the_bodies_without_losses() {
        let mut p = params();
        p.boiler_to_ambient = WattsPerKelvin::new(0.0);
        p.group_to_ambient = WattsPerKelvin::new(0.0);
        let mut m = Boiler::at(ROOM);
        run(&mut m, &p, 120, &drive(1_000.0, 0.0));
        let room = f64::from(ROOM.get());
        let stored = f64::from(p.element.get()) * (m.element - room)
            + f64::from(p.boiler.get()) * (m.boiler - room)
            + f64::from(p.group.get()) * (m.group - room);
        let supplied = 1_000.0 * 120.0;
        assert!(
            (stored - supplied).abs() / supplied < 0.001,
            "{stored} vs {supplied}"
        );
    }

    #[test]
    fn the_boiler_settles_where_heater_power_equals_the_losses() {
        let p = params();
        let mut m = Boiler::at(ROOM);
        let heater = 20.0;
        run(&mut m, &p, 20_000, &drive(heater, 0.0));
        // Steady state: the boiler loses to air directly, and through the
        // group (two conductances in series).
        let (gbg, gga) = (p.boiler_to_group.get(), p.group_to_ambient.get());
        let total = p.boiler_to_ambient.get() + gbg * gga / (gbg + gga);
        let expected = ROOM.get() + heater / total;
        assert!(
            (m.boiler().get() - expected).abs() < 0.01,
            "{m:?} vs {expected}"
        );
        assert!(m.group() < m.boiler(), "the group trails the boiler");
    }

    #[test]
    fn the_boiler_keeps_rising_after_the_heater_stops() {
        let p = params();
        let mut m = Boiler::at(ROOM);
        run(&mut m, &p, 60, &drive(1_000.0, 0.0));
        let at_cutoff = m.boiler();
        run(&mut m, &p, 10, &drive(0.0, 0.0));
        assert!(
            m.boiler() > at_cutoff,
            "the element's stored heat overshoots"
        );
    }

    #[test]
    fn flow_cools_the_boiler_at_the_rate_the_water_carries_away() {
        let p = params();
        let mut m = Boiler::at(Celsius::new(90.0));
        m.step(&p, DT, &drive(0.0, 2.0));
        // Water carries away 2 mL/s × 4.18 J/(mL·K) × 70 °C; air takes
        // 0.5 W/K × 70 °C; the group is at the boiler's temperature.
        let watts = 2.0 * WATER_HEAT_PER_ML_K * 70.0 + 0.5 * 70.0;
        let expected = watts / f64::from(p.boiler.get()) * 0.01;
        let fell = 90.0 - m.boiler;
        assert!(
            (fell - expected).abs() / expected < 1e-6,
            "{fell} vs {expected}"
        );
    }

    #[test]
    fn a_tc_lag_covers_63_percent_of_a_step_in_one_time_constant() {
        let tau = Millis::from_millis(3_000);
        let mut reading = 20.0;
        for _ in 0..300 {
            reading = lag(reading, 120.0, tau, DT);
        }
        // 1 − 1/e = 63.2 %; Euler at dt/tau = 1/300 lands within 0.1 °C.
        assert!((reading - 83.2).abs() < 0.1, "{reading}");
    }

    #[test]
    fn a_zero_lag_reads_the_body_exactly() {
        assert_eq!(lag(20.0, 93.0, Millis::from_millis(0), DT), 93.0);
    }

    #[test]
    fn leaving_steam_cools_the_boiler_by_its_latent_heat() {
        let p = params();
        let (mut closed, mut open) = (Boiler::at(ROOM), Boiler::at(ROOM));
        let heating = drive(1_000.0, 0.0);
        let steaming = Drive {
            steam: Watts::new(500.0),
            ..heating
        };
        closed.step(&p, Millis::from_millis(1_000), &heating);
        open.step(&p, Millis::from_millis(1_000), &steaming);
        let cooler = (closed.boiler() - open.boiler()).get();
        assert!((cooler - 500.0 / p.boiler.get()).abs() < 1e-4, "{cooler}");
    }
}
