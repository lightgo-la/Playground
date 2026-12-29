use std::cell::RefCell;
use std::collections::HashMap;

use log::{Level, LevelFilter, Log, Metadata, Record};

thread_local! {
    static POLLS: RefCell<HashMap<u32, u64>> = RefCell::default();
    static LOGS: RefCell<Vec<(Level, String)>> = const { RefCell::new(Vec::new()) };
}

pub fn polls(task_id: u32) -> u64 {
    POLLS.with_borrow(|polls| polls.get(&task_id).copied().unwrap_or(0))
}

#[unsafe(no_mangle)]
fn _embassy_trace_task_exec_begin(_executor_id: u32, task_id: u32) {
    POLLS.with_borrow_mut(|polls| *polls.entry(task_id).or_default() += 1);
}

#[unsafe(no_mangle)]
fn _embassy_trace_poll_start(_executor_id: u32) {}
#[unsafe(no_mangle)]
fn _embassy_trace_task_new(_executor_id: u32, _task_id: u32) {}
#[unsafe(no_mangle)]
fn _embassy_trace_task_end(_executor_id: u32, _task_id: u32) {}
#[unsafe(no_mangle)]
fn _embassy_trace_task_exec_end(_executor_id: u32, _task_id: u32) {}
#[unsafe(no_mangle)]
fn _embassy_trace_task_ready_begin(_executor_id: u32, _task_id: u32) {}
#[unsafe(no_mangle)]
fn _embassy_trace_executor_idle(_executor_id: u32) {}

struct FirmwareLog;

impl Log for FirmwareLog {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.target().starts_with("boiler_firmware")
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            LOGS.with_borrow_mut(|logs| logs.push((record.level(), record.args().to_string())));
        } else if record.level() <= Level::Warn {
            eprintln!("[{}] {}: {}", record.level(), record.target(), record.args());
        }
    }

    fn flush(&self) {}
}

pub fn install_log() {
    // Already set when a second simulator is created.
    let _ = log::set_logger(&FirmwareLog);
    log::set_max_level(LevelFilter::Debug);
}

pub fn take_logs() -> Vec<(Level, String)> {
    LOGS.take()
}
