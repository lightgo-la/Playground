use std::time::Duration;

use boiler_firmware::{BREW_TARGET_C, Command, Gains, INTEGRAL_LIMIT, Pid, SAFETY_CUTOFF_C, STEAM_TARGET_C};

use super::*;

const MS: Duration = Duration::from_millis(1);
const FRAME: Duration = Duration::from_micros(16_667);

fn run(sim: &mut Simulator, seconds: f64) {
    sim.advance(Duration::from_secs_f64(seconds));
}

fn texts(sim: &mut Simulator) -> Vec<String> {
    sim.take_logs().into_iter().map(|(_, text)| text).collect()
}

#[test]
fn heats_to_brew_target_without_large_overshoot() {
    let mut sim = Simulator::new();
    let mut peak: f64 = 0.0;
    let mut reached = None;
    for second in 0..300 {
        run(&mut sim, 1.0);
        peak = peak.max(sim.plant().boiler_c);
        if reached.is_none() && sim.plant().boiler_c > 92.0 {
            reached = Some(second);
        }
    }
    assert!(reached.is_some_and(|second| second < 90));
    assert!(peak < 96.0, "peak {peak}");
    assert!((sim.plant().boiler_c - f64::from(BREW_TARGET_C)).abs() < 0.5);
}

#[test]
fn mode_button_switches_target_after_debounce() {
    let mut sim = Simulator::new();
    run(&mut sim, 1.0);
    sim.press_mode_button();
    sim.advance(49 * MS);
    assert_eq!(texts(&mut sim), ["PIN_14 falling edge interrupt detected (50ms debounce started)"]);
    sim.advance(251 * MS);
    assert_eq!(sim.status().target_c, STEAM_TARGET_C);
    assert_eq!(
        texts(&mut sim),
        ["PIN_14 debounce complete → TARGET_TEMP.signal(135.0°C)", "Target setpoint updated: 135.0°C (integral reset)",]
    );
    sim.press_mode_button();
    sim.advance(300 * MS);
    assert_eq!(sim.status().target_c, BREW_TARGET_C);
}

#[test]
fn short_contact_bounce_is_ignored() {
    let mut sim = Simulator::new();
    run(&mut sim, 1.0);
    sim.pins.set_button(false);
    sim.advance(20 * MS);
    sim.pins.set_button(true);
    run(&mut sim, 1.0);
    assert_eq!(sim.status().target_c, BREW_TARGET_C);
    assert!(texts(&mut sim).iter().any(|text| text.contains("bounce")));
}

#[test]
fn overheat_latches_cutoff_until_cooled_and_cleared() {
    let mut sim = Simulator::new();
    sim.preheat();
    sim.set_overheat_fault(true);
    let mut waited = 0.0;
    while !sim.status().cutoff_latched {
        run(&mut sim, 0.1);
        waited += 0.1;
        assert!(waited < 60.0, "cutoff never tripped");
    }
    // Must trip on the first sample (200 ms) past 145°C.
    assert!(sim.plant().boiler_c < f64::from(SAFETY_CUTOFF_C) + 1.5);

    run(&mut sim, 60.0);
    assert!(sim.plant().boiler_c > 160.0 && sim.plant().boiler_c < 165.0);
    sim.take_logs();
    sim.clear_cutoff();
    run(&mut sim, 0.3);
    assert!(sim.status().cutoff_latched, "must not clear while hot");
    assert!(texts(&mut sim)[0].contains("still above cutoff threshold"));

    sim.set_overheat_fault(false);
    let mut cooling = 0;
    while sim.plant().boiler_c >= f64::from(SAFETY_CUTOFF_C) - 1.0 {
        run(&mut sim, 1.0);
        cooling += 1;
        assert!(!sim.pins.ssr_high.get() && sim.status().duty == 0.0, "SSR must stay off while latched");
        assert!(cooling < 200);
    }
    // The PID asks for 0% while hot anyway, so cool down until it wants heat.
    sim.set_shot(true);
    while sim.plant().boiler_c > 80.0 {
        run(&mut sim, 1.0);
        assert!(!sim.pins.ssr_high.get() && sim.status().duty == 0.0, "SSR turned on while latched");
    }
    sim.set_shot(false);
    assert!(sim.status().cutoff_latched, "must not clear by itself");
    sim.clear_cutoff();
    run(&mut sim, 0.3);
    assert!(!sim.status().cutoff_latched);
}

#[test]
fn broken_sensor_shuts_heater_down() {
    let mut sim = Simulator::new();
    run(&mut sim, 1.0);
    assert!(sim.pins.ssr_high.get());
    sim.signals.boiler_temp.signal(f32::NAN);
    sim.advance(Duration::ZERO);
    assert!(sim.status().cutoff_latched && !sim.pins.ssr_high.get());
}

#[test]
fn ssr_on_time_matches_duty() {
    let mut sim = Simulator::new();
    run(&mut sim, 300.0);
    let (mut on_ms, mut duty_sum) = (0.0, 0.0);
    for _ in 0..20_000 {
        sim.advance(MS);
        on_ms += f32::from(u8::from(sim.pins.ssr_high.get()));
        duty_sum += sim.status().duty;
    }
    assert!(duty_sum / 20_000.0 > 0.05);
    assert!((on_ms - duty_sum).abs() / 20_000.0 < 0.01);
}

#[test]
fn shot_droops_then_recovers() {
    let mut sim = Simulator::new();
    run(&mut sim, 300.0);
    sim.set_shot(true);
    run(&mut sim, 30.0);
    let droop = f64::from(BREW_TARGET_C) - sim.plant().boiler_c;
    sim.set_shot(false);
    run(&mut sim, 120.0);
    assert!(droop > 1.0 && droop < 8.0);
    assert!((sim.plant().boiler_c - f64::from(BREW_TARGET_C)).abs() < 0.7);
}

#[test]
fn result_does_not_depend_on_frame_size() {
    let mut by_frame = Simulator::new();
    for _ in 0..600 {
        by_frame.advance(FRAME);
    }
    let elapsed = Duration::from_secs_f64(by_frame.elapsed_s());
    let (at_once, duty) = std::thread::spawn(move || {
        let mut sim = Simulator::new();
        sim.advance(elapsed);
        (sim.plant().clone(), sim.status().duty)
    })
    .join()
    .unwrap();
    assert!((by_frame.plant().boiler_c - at_once.boiler_c).abs() < 0.01);
    assert!((by_frame.status().duty - duty).abs() < 0.01);
}

#[test]
fn paused_controls_still_apply() {
    let mut sim = Simulator::new();
    run(&mut sim, 60.0);
    sim.set_overheat_fault(true);
    run(&mut sim, 60.0);
    assert!(sim.status().cutoff_latched);
    sim.reset();
    sim.advance(Duration::ZERO);
    assert!(!sim.status().cutoff_latched);
    assert_eq!((sim.plant(), sim.elapsed_s()), (&Plant::new(BoilerSpec::default()), 0.0));
    assert!(sim.history().is_empty());
}

#[test]
fn history_is_bounded_and_tasks_are_polled() {
    let mut sim = Simulator::new();
    run(&mut sim, HISTORY_S * 2.0);
    let polls = sim.task_polls();
    assert_eq!(polls[0], 1801, "once at 0 s, then every 200 ms");
    assert!(polls[1] > polls[0]);
    assert_eq!(polls[2], 1, "only the initial poll without a button press");
    let history = sim.history();
    let span = history.back().unwrap().t_s - history.front().unwrap().t_s;
    assert!(span <= HISTORY_S && span > HISTORY_S - 1.0);
}

#[test]
fn integral_is_clamped_and_cleared_with_zero_gain() {
    let mut pid = Pid::default();
    for _ in 0..1000 {
        pid.update(93.0, 25.0, 0.2);
    }
    assert_eq!(pid.update(93.0, 25.0, 0.2).i, INTEGRAL_LIMIT);
    pid.gains = Gains { ki: 0.0, ..Gains::default() };
    assert_eq!(pid.update(93.0, 25.0, 0.2).i, 0.0);
}

#[test]
fn preheat_does_not_kick_the_derivative() {
    let mut sim = Simulator::new();
    run(&mut sim, 1.0);
    sim.preheat();
    run(&mut sim, 0.2);
    assert!(sim.status().terms.d.abs() < 5.0, "{:?}", sim.status().terms);
    assert_eq!(sim.signals.command.try_take(), None::<Command>);
}

#[test]
fn setpoint_change_applies_to_the_active_mode_only() {
    let mut sim = Simulator::new();
    run(&mut sim, 1.0);
    let mut setup = Setup::default();
    setup.setpoints.steam_c = 128.0;
    sim.apply(&setup);
    run(&mut sim, 0.4);
    assert_eq!((sim.mode(), sim.status().target_c), (Mode::Brew, BREW_TARGET_C));
    setup.setpoints.brew_c = 90.0;
    sim.apply(&setup);
    run(&mut sim, 0.4);
    assert_eq!(sim.status().target_c, 90.0);
    sim.press_mode_button();
    run(&mut sim, 0.4);
    assert_eq!((sim.mode(), sim.status().target_c), (Mode::Steam, 128.0));
}

#[test]
fn calculation_matches_hand_checks() {
    let mut sim = Simulator::new();
    let setup = Setup::default();
    let report = calc::calculate(&mut sim, &setup, Gains::default());

    // Holding power equals heat loss: 2 W/K × 68 K = 136 W.
    assert!((report.hold_w - 136.0).abs() < 7.0);
    // At least the heat to warm water and brass: 893.9 J/K × 67 K ≈ 16.6 Wh.
    let heat_up_wh = report.heat_up_wh.unwrap();
    assert!(heat_up_wh > 16.6 && heat_up_wh < 21.0, "{heat_up_wh}");
    // That takes at least 43 s at 1400 W.
    assert!(report.heat_up_s.unwrap() > 43.0 && report.heat_up_s.unwrap() < 75.0);
    assert!(report.steady_error_c.abs() < 0.2);
    assert!(report.settle_s.is_some() && report.recovery_s.is_some() && report.to_steam_s.is_some());
    assert!(!report.cutoff_tripped);
}

#[test]
fn calculation_is_repeatable_and_follows_options() {
    let mut sim = Simulator::new();
    let setup = Setup::default();
    let first = calc::calculate(&mut sim, &setup, Gains::default());
    let mut strong = setup;
    strong.spec.heater_w = 2400.0;
    let faster = calc::calculate(&mut sim, &strong, Gains::default());
    assert!(faster.heat_up_s < first.heat_up_s);
    let mut leaky = setup;
    leaky.spec.loss_w_per_k = 4.0;
    let costly = calc::calculate(&mut sim, &leaky, Gains::default());
    assert!((costly.hold_w - 272.0).abs() < 14.0, "{}", costly.hold_w);
    // No state may carry over between runs, apart from PWM and sample phase.
    let again = calc::calculate(&mut sim, &setup, Gains::default());
    assert!((again.heat_up_s.unwrap() - first.heat_up_s.unwrap()).abs() < 0.5);
    assert!((again.overshoot_c - first.overshoot_c).abs() < 0.1);
}

#[test]
fn weak_heater_is_reported_as_not_reached() {
    let mut sim = Simulator::new();
    let mut setup = Setup::default();
    setup.spec.heater_w = 300.0;
    setup.spec.loss_w_per_k = 8.0;
    let report = calc::calculate(&mut sim, &setup, Gains::default());
    assert_eq!((report.heat_up_s, report.heat_up_wh, report.settle_s), (None, None, None));
    assert_eq!((report.recovery_s, report.to_steam_s), (None, None));
    // Equilibrium at full power: 25 + 300/8 = 62.5°C.
    assert!((report.steady_error_c - (62.5 - 93.0)).abs() < 0.5, "{}", report.steady_error_c);
}

#[test]
fn aggressive_steam_setpoint_reports_cutoff() {
    let mut sim = Simulator::new();
    let mut setup = Setup::default();
    setup.setpoints.steam_c = 140.0;
    setup.spec.heater_w = 3000.0;
    let gains = Gains { kp: 20.0, ki: 2.0, kd: 0.0 };
    assert!(calc::calculate(&mut sim, &setup, gains).cutoff_tripped);
    // A latched cutoff must not leak into the next run.
    assert!(!calc::calculate(&mut sim, &Setup::default(), Gains::default()).cutoff_tripped);
}

#[test]
fn calculator_thread_does_not_disturb_the_live_simulation() {
    let mut live = Simulator::new();
    run(&mut live, 10.0);
    let before = (live.plant().clone(), live.elapsed_s());
    let (sent, done) = std::sync::mpsc::channel();
    let mut calculator = Calculator::new(move || sent.send(()).unwrap());
    calculator.start(Setup::default(), Gains::default());
    assert!(calculator.running());
    done.recv_timeout(Duration::from_secs(60)).unwrap();
    assert!(calculator.poll().is_some() && !calculator.running());
    assert_eq!(before, (live.plant().clone(), live.elapsed_s()));
}
