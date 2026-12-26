use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use windows::Win32::UI::Input::XboxController::{
    XInputGetState, XInputSetState, XINPUT_STATE, XINPUT_VIBRATION,
};

use crate::backends::BackendEvent;

/// Sets left (low-freq) and right (high-freq) rumble motor intensity in `0..=100`%.
pub fn set_vibration(slot: u32, left_pct: u8, right_pct: u8) -> Result<(), String> {
    if slot >= 4 {
        return Err(format!("invalid XInput slot {slot}"));
    }
    let left_speed = ((left_pct.min(100) as u32) * 65535 / 100) as u16;
    let right_speed = ((right_pct.min(100) as u32) * 65535 / 100) as u16;
    let vib = XINPUT_VIBRATION {
        wLeftMotorSpeed: left_speed,
        wRightMotorSpeed: right_speed,
    };
    let res = unsafe { XInputSetState(slot, &vib) };
    if res == 0 {
        Ok(())
    } else {
        Err(format!("XInputSetState failed with code {res}"))
    }
}

/// Lightweight XInput side-channel polling split L/R triggers only while active.
pub struct XInputPoller {
    running: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl XInputPoller {
    pub fn start(sender: std::sync::mpsc::Sender<BackendEvent>) -> Self {
        let running = Arc::new(AtomicBool::new(true));
        let flag = Arc::clone(&running);

        let handle = thread::Builder::new()
            .name("tracehid-xinput".into())
            .spawn(move || {
                let mut prev = [(0u8, 0u8); 4];
                while flag.load(Ordering::Relaxed) {
                    let mut any_connected = false;
                    for slot in 0..4u32 {
                        let mut state = XINPUT_STATE::default();
                        let res = unsafe { XInputGetState(slot, &mut state) };
                        if res == 0 {
                            any_connected = true;
                            let lt = state.Gamepad.bLeftTrigger;
                            let rt = state.Gamepad.bRightTrigger;
                            if prev[slot as usize] != (lt, rt) {
                                prev[slot as usize] = (lt, rt);
                                let _ = sender.send(BackendEvent::XInputTriggers {
                                    slot,
                                    left: lt,
                                    right: rt,
                                });
                            }
                        }
                    }
                    // Sleep longer when no XInput controller is plugged in to keep CPU at 0%.
                    thread::sleep(Duration::from_millis(if any_connected { 8 } else { 250 }));
                }
            })
            .expect("failed to spawn xinput poller");

        Self {
            running,
            handle: Some(handle),
        }
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for XInputPoller {
    fn drop(&mut self) {
        self.stop();
    }
}
