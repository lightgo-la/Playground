use std::time::Duration;

use boiler_firmware::Mode;
use eframe::egui::{Id, Shape, accesskit::Role, vec2};
use egui_kittest::{Harness, kittest::Queryable};

use super::App;

/// Time only moves through `advance`.
fn harness(width: f32, height: f32) -> Harness<'static, App> {
    let mut harness = Harness::builder().with_size(vec2(width, height)).build_eframe(|cc| {
        let mut app = App::new(&cc.egui_ctx);
        app.running = false;
        app
    });
    harness.run_steps(3);
    harness
}

fn click(harness: &mut Harness<App>, label: &str) {
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run_steps(3);
}

fn advance(harness: &mut Harness<App>, seconds: f64) {
    harness.state_mut().sim.advance(Duration::from_secs_f64(seconds));
    harness.run_steps(2);
}

fn log_has(harness: &Harness<App>, text: &str) -> bool {
    harness.state().log.iter().any(|line| line.text.contains(text))
}

/// egui only paints a warning over widgets that share an ID, it never fails.
fn assert_no_id_clash(harness: &Harness<App>) {
    fn visit(shape: &Shape) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(visit),
            Shape::Text(text) => assert!(!text.galley.text().contains("use of"), "ID clash: {}", text.galley.text()),
            _ => {}
        }
    }
    harness.output().shapes.iter().for_each(|clipped| visit(&clipped.shape));
}

#[test]
fn cards_fit_at_every_width_and_state() {
    for (width, height) in [
        (640.0, 480.0),
        (799.0, 700.0),
        (832.0, 700.0),
        (1000.0, 800.0),
        (1231.0, 900.0),
        (1232.0, 700.0),
        (1440.0, 960.0),
        (2560.0, 1400.0),
    ] {
        let mut harness = harness(width, height);
        assert_no_id_clash(&harness);
        harness.state_mut().setup.open = true;
        harness.state_mut().sim.set_shot(true);
        harness.state_mut().sim.set_overheat_fault(true);
        advance(&mut harness, 90.0);
        assert!(harness.state().sim.status().cutoff_latched);
        assert_no_id_clash(&harness);
    }
}

#[test]
fn header_items_do_not_overlap() {
    for width in [640.0, 900.0, 1261.0, 1262.0, 1300.0, 1440.0] {
        let mut harness = harness(width, 900.0);
        harness.state_mut().sim.set_overheat_fault(true);
        advance(&mut harness, 90.0);
        let rects: Vec<_> = [
            "Embassy Espresso Boiler PID Simulator",
            "SAFETY CUTOFF",
            "Options & Calculate",
            "Resume",
            "Preheat (90°C)",
            "Reset (25°C)",
            "1x",
            "2x",
            "5x",
        ]
        .map(|label| (label, harness.get_by_label(label).rect()))
        .into();
        for (index, (name, rect)) in rects.iter().enumerate() {
            assert!(rect.left() >= 0.0 && rect.right() <= width, "{width}: {name} is outside the window");
            for (other, other_rect) in &rects[index + 1..] {
                assert!(!rect.shrink(0.5).intersects(*other_rect), "{width}: {name} overlaps {other}");
            }
        }
    }
}

#[test]
fn hardware_buttons_drive_the_firmware() {
    let mut harness = harness(1440.0, 960.0);
    click(&mut harness, "Toggle brew / steam mode");
    advance(&mut harness, 0.4);
    assert_eq!(harness.state().sim.mode(), Mode::Steam);
    assert!(log_has(&harness, "debounce complete → TARGET_TEMP.signal(135.0°C)"));
    harness.get_by_label("Steam Mode (135.0°C)");

    click(&mut harness, "Pull espresso shot");
    assert!(harness.state().sim.plant().shot);
    click(&mut harness, "Pull espresso shot");
    assert!(!harness.state().sim.plant().shot);

    click(&mut harness, "Preheat (90°C)");
    assert_eq!(harness.state().sim.plant().boiler_c, 90.0);

    click(&mut harness, "Fault OFF");
    advance(&mut harness, 60.0);
    assert!(harness.state().sim.status().cutoff_latched);
    click(&mut harness, "Fault ON");
    click(&mut harness, "Clear Safety Cutoff (Re-enable Heater)");
    assert!(log_has(&harness, "still above cutoff threshold"));
    advance(&mut harness, 120.0);
    click(&mut harness, "Clear Safety Cutoff (Re-enable Heater)");
    assert!(!harness.state().sim.status().cutoff_latched, "must clear right away even when paused");
    harness.get_by_label("Clear Safety Cutoff (System Nominal)");

    click(&mut harness, "Reset (25°C)");
    assert_eq!(harness.state().sim.elapsed_s(), 0.0);
    click(&mut harness, "Clear Logs");
    assert!(harness.state().log.is_empty());
}

#[test]
fn run_controls_and_gains() {
    let mut harness = harness(1440.0, 960.0);
    click(&mut harness, "Resume");
    assert!(harness.state().running);
    harness.get_by_role_and_label(Role::Button, "Pause");
    harness.get_by_label("5x").click();
    harness.run_steps(2);
    assert_eq!(harness.state().speed, 5);
    let start = harness.state().sim.elapsed_s();
    harness.state_mut().tick(Duration::from_millis(100));
    let passed = harness.state().sim.elapsed_s() - start;
    assert!((passed - 0.5).abs() < 0.001, "{passed}");

    harness.state_mut().gains.kp = 20.0;
    click(&mut harness, "Restore Defaults");
    assert_eq!(harness.state().gains.kp, 8.0);
    let slider = harness.get_by_role_and_label(Role::Slider, "Kp (Proportional Gain)");
    slider.focus();
    harness.run_steps(2);
    harness.key_press(eframe::egui::Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(harness.state().gains.kp, 8.5);
}

#[test]
fn options_apply_to_the_live_simulation_and_calculate() {
    let mut harness = harness(1440.0, 960.0);
    click(&mut harness, "Options & Calculate");
    harness.state_mut().setup.setup.spec.heater_w = 2000.0;
    harness.state_mut().setup.setup.setpoints.brew_c = 95.0;
    harness.run_steps(2);
    advance(&mut harness, 0.4);
    assert_eq!(harness.state().sim.plant().spec.heater_w, 2000.0);
    assert_eq!(harness.state().sim.status().target_c, 95.0);

    for round in 0..2 {
        click(&mut harness, "Calculate");
        let expected = 95.0 - f32::from(round as u8);
        for _ in 0..600 {
            harness.run_steps(1);
            if harness.state().setup.latest.is_some_and(|latest| latest.setup.setpoints.brew_c == expected) {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let latest = harness.state().setup.latest.expect("calculation did not finish");
        assert_eq!(latest.setup.setpoints.brew_c, expected);
        assert!(latest.report.heat_up_s.is_some());
        harness.state_mut().setup.setup.setpoints.brew_c = 94.0;
        harness.run_steps(2);
    }
    harness.get_by_label("Previous");
    assert_no_id_clash(&harness);

    click(&mut harness, "Restore Default Options");
    advance(&mut harness, 0.4);
    assert_eq!(harness.state().sim.status().target_c, 93.0);
    harness.get_by_label("Options or gains changed. Calculate again to update.");
}

#[test]
fn licenses_are_readable_in_the_app() {
    let mut harness = harness(1440.0, 960.0);
    click(&mut harness, "Options & Calculate");
    click(&mut harness, "Open-Source Licenses");
    harness.get_by_label("Font: Inter 3.19");
    let notices = include_str!("../../THIRD-PARTY-NOTICES.txt");
    let font = super::theme::mono_font(10.5);
    for symbol in notices.chars().filter(|symbol| !symbol.is_control()) {
        assert!(harness.ctx.fonts_mut(|fonts| fonts.has_glyph(&font, symbol)), "no glyph for {symbol:?}");
    }
}

#[test]
fn licenses_fit_in_the_smallest_window() {
    let mut harness = harness(640.0, 480.0);
    harness.state_mut().licenses_open = true;
    harness.run_steps(3);
    let window = harness.ctx.memory(|memory| memory.area_rect(Id::unique("licenses"))).unwrap();
    assert!(harness.ctx.content_rect().contains_rect(window), "{window:?}");
    assert_no_id_clash(&harness);
}

/// Saves the main screens as PNG when `SHOTS=<folder>` is set.
#[test]
fn screenshots() {
    let Ok(folder) = std::env::var("SHOTS") else { return };
    let shoot = |harness: &mut Harness<App>, name: &str| {
        harness.render().expect("render failed").save(format!("{folder}/{name}.png")).unwrap();
    };
    let mut harness = harness(1440.0, 960.0);
    advance(&mut harness, 1.3);
    shoot(&mut harness, "1-start");
    advance(&mut harness, 118.0);
    harness.state_mut().sim.set_shot(true);
    advance(&mut harness, 20.05);
    harness.hover_at(eframe::egui::pos2(420.0, 300.0));
    harness.run_steps(2);
    shoot(&mut harness, "2-shot");
    harness.state_mut().sim.set_shot(false);
    click(&mut harness, "Toggle brew / steam mode");
    advance(&mut harness, 60.0);
    click(&mut harness, "Fault OFF");
    advance(&mut harness, 40.0);
    shoot(&mut harness, "3-cutoff");
    click(&mut harness, "Options & Calculate");
    for _ in 0..2 {
        click(&mut harness, "Calculate");
        while harness.state().setup.latest.is_none() || harness.query_by_label("Calculating...").is_some() {
            std::thread::sleep(Duration::from_millis(50));
            harness.run_steps(1);
        }
        harness.state_mut().setup.setup.spec.heater_w = 2000.0;
        harness.run_steps(2);
    }
    shoot(&mut harness, "4-options");
    click(&mut harness, "Open-Source Licenses");
    shoot(&mut harness, "8-licenses");
    for (width, height, name) in [(1000.0, 1500.0, "5-medium"), (640.0, 900.0, "6-small")] {
        let mut harness = self::harness(width, height);
        advance(&mut harness, 100.0);
        shoot(&mut harness, name);
    }
    let mut harness = self::harness(700.0, 900.0);
    harness.state_mut().setup.open = true;
    harness.run_steps(3);
    shoot(&mut harness, "7-small-options");
}
