use std::cell::{Cell, RefCell};
use std::task::Waker;

use embassy_time_driver::{Driver, time_driver_impl};
use embassy_time_queue_utils::Queue;

// One clock per thread, so the calculation thread never moves the live simulation's time.
thread_local! {
    static NOW_US: Cell<u64> = const { Cell::new(0) };
    static ALARMS: RefCell<Queue> = const { RefCell::new(Queue::new()) };
}

struct VirtualClock;

impl Driver for VirtualClock {
    fn now(&self) -> u64 {
        NOW_US.get()
    }

    fn schedule_wake(&self, at: u64, waker: &Waker) {
        ALARMS.with_borrow_mut(|alarms| alarms.schedule_wake(at, waker));
    }
}

time_driver_impl!(static CLOCK: VirtualClock = VirtualClock);

pub fn now_us() -> u64 {
    NOW_US.get()
}

pub fn set_now_us(now: u64) {
    debug_assert!(now >= now_us(), "clock must not go backwards");
    NOW_US.set(now);
}

/// Returns the next alarm time, or `u64::MAX` if there is none.
pub fn fire_alarms() -> u64 {
    ALARMS.with_borrow_mut(|alarms| alarms.next_expiration(now_us()))
}
