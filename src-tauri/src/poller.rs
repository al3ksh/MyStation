//! Sensor thread. `Active` (a window is open): every sensor each second, streamed as
//! `telemetry`. `Idle` (tray only): battery every 30 s. BIOS modes are read once at startup on a
//! helper thread, again only if that failed; after that only the app's own writes change them.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use chrono::{DateTime, Local, NaiveDateTime};
use mystation_core::automation::Inputs;
use mystation_core::bluetooth::{self, BtDevice, LowBattery};
use mystation_core::counters::{DriveInfo, drive_snapshots};
use mystation_core::display::Connection;
use mystation_core::history::{HealthEntry, HistorySample};
use mystation_core::power_mode::SourceWatch;
use mystation_core::power_source::{self, BatteryStint, POWER_PROVIDER, POWER_SOURCE_EVENT, PowerSourceEvent};
use mystation_core::sensors::{
    BatteryRaw, CpuSnapshot, CpuTimes, PowerWindow, Telemetry, battery_from_raw, load_between, parse_dcim,
    power_flow,
};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::platform::{self, CountersReader, CpuPerfReader, CpuPowerReader, GpuReader, WmiReaders};
use crate::state::{Core, PollMode, PollMsg};
use crate::sync::LockExt;

const ACTIVE_INTERVAL: Duration = Duration::from_secs(1);
const IDLE_INTERVAL: Duration = Duration::from_secs(30);
/// CPU load is a delta between two samples; after Idle the previous one is stale.
const LOAD_BASELINE: Duration = Duration::from_millis(250);
/// Drive names and SMART temperatures change slowly; each read opens every drive.
const DRIVE_INFO_INTERVAL: Duration = Duration::from_secs(10);
/// Ticks further apart than this: the laptop slept, and what happened meanwhile is in the log.
const SLEPT_MS: i64 = 120_000;
/// Dell Command | Monitor's service can start minutes after the app at sign-in.
const DCIM_ATTEMPTS: u32 = 10;
/// Reads of the BIOS modes at startup, and the wait between them.
const BIOS_ATTEMPTS: u32 = 3;
const BIOS_RETRY: Duration = Duration::from_secs(30);

pub fn spawn(app: AppHandle, rx: Receiver<PollMsg>) {
    std::thread::Builder::new()
        .name("poller".into())
        .spawn(move || Poller::new(app).run(rx))
        .expect("failed to spawn poller thread");
}

struct Poller {
    app: AppHandle,
    // WMI connections are !Send, so they are created on this thread.
    wmi: Option<WmiReaders>,
    gpu: GpuReader,
    cpu_power: Option<CpuPowerReader>,
    cpu_perf: Option<CpuPerfReader>,
    counters: Option<CountersReader>,
    drive_info: Vec<DriveInfo>,
    last_drive_info: Option<Instant>,
    power_window: PowerWindow,
    /// Refreshed on the slow tick: adapters get swapped.
    adapter_w: Option<u32>,
    cpu_prev: CpuTimes,
    last_slow: Option<Instant>,
    dcim_attempts: u32,
    /// The BIOS modes are read, or won't be: until then routines can't know what they change.
    bios_ready: Arc<AtomicBool>,
    /// The design capacity last read: the class it comes from sometimes fails for one tick.
    design_mwh: u32,
    low_peripherals: LowBattery,
    source: SourceWatch,
    /// Routine inputs read on the slow tick; `None` until the first read.
    wifi: Option<Option<String>>,
    displays: Option<u32>,
    bt_connected: Option<Vec<String>>,
    /// The power source on the last tick; `None` before the first battery read.
    on_ac: Option<bool>,
    /// The time on battery if the app starts unplugged, from the event log.
    startup_stint: BatteryStint,
    /// The last unplugging in the log.
    last_unplug: Option<NaiveDateTime>,
    /// Wall clock of the last tick.
    last_tick_ms: i64,
    /// Reads of the log still to do: Windows can log a change some seconds after a boot or wake.
    log_reads: u32,
}

impl Poller {
    fn new(app: AppHandle) -> Self {
        let wmi = WmiReaders::new().ok();
        let dcm = wmi.as_ref().is_some_and(WmiReaders::dcm_available);
        app.state::<Core>().update(|s| {
            s.availability.wmi = wmi.is_some();
            s.availability.dcm = dcm;
        });
        let events = power_source_events();
        let now = Local::now().timestamp_millis();
        Self {
            startup_stint: power_source::current_stint(events.first(), now - platform::uptime_ms()),
            last_unplug: last_unplug(&events),
            last_tick_ms: now,
            log_reads: 2,
            on_ac: None,
            app,
            wmi,
            gpu: GpuReader::new(),
            cpu_power: CpuPowerReader::new(),
            cpu_perf: CpuPerfReader::new(),
            counters: CountersReader::new(),
            drive_info: Vec::new(),
            last_drive_info: None,
            power_window: PowerWindow::default(),
            adapter_w: None,
            cpu_prev: platform::cpu_times(),
            last_slow: None,
            dcim_attempts: 0,
            bios_ready: Arc::default(),
            design_mwh: 0,
            low_peripherals: LowBattery::default(),
            source: SourceWatch::default(),
            wifi: None,
            displays: None,
            bt_connected: None,
        }
    }

    fn run(mut self, rx: Receiver<PollMsg>) {
        let mut mode = PollMode::Idle;
        self.spawn_bios_read();
        loop {
            self.tick(mode);
            let interval = if mode == PollMode::Active { ACTIVE_INTERVAL } else { IDLE_INTERVAL };
            match rx.recv_timeout(interval) {
                Ok(PollMsg::Wake) => {}
                Ok(PollMsg::Mode(next)) => {
                    if next == PollMode::Idle {
                        self.gpu.release();
                        self.power_window = PowerWindow::default();
                        *self.app.state::<Core>().telemetry.lock_ok() = None;
                    } else if mode == PollMode::Idle {
                        self.cpu_prev = platform::cpu_times();
                        if let Some(r) = &mut self.cpu_power {
                            r.read();
                        }
                        if let Some(r) = &mut self.cpu_perf {
                            r.read();
                        }
                        if let Some(r) = &mut self.counters {
                            r.read();
                        }
                        std::thread::sleep(LOAD_BASELINE);
                    }
                    mode = next;
                    // A mode switch samples the cheap sensors at once.
                    self.last_slow = None;
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    }

    fn tick(&mut self, mode: PollMode) {
        let now_ms = Local::now().timestamp_millis();
        let slept = now_ms - self.last_tick_ms > SLEPT_MS;
        self.last_tick_ms = now_ms;
        let slow = slept || self.last_slow.is_none_or(|t| t.elapsed() >= IDLE_INTERVAL);
        if slept {
            self.log_reads = 2;
        }
        let events = (slow && self.log_reads > 0).then(|| {
            self.log_reads -= 1;
            power_source_events()
        });
        if let Some(events) = &events {
            self.last_unplug = last_unplug(events).or(self.last_unplug);
        }
        let mut raw = self.battery();
        if slow {
            self.reconnect(raw.is_none());
            raw = raw.or_else(|| self.battery());
        }
        if let Some(r) = &raw {
            let inputs = Inputs {
                battery_pct: battery_from_raw(r).percent,
                wifi: self.wifi.clone(),
                displays: self.displays,
                bluetooth: self.bt_connected.clone(),
                last_unplug: self.last_unplug,
                ..Inputs::at(Local::now().naive_local(), r.power_online)
            };
            let ready = self.bios_ready.load(Ordering::Acquire);
            let routed = ready && crate::automation::tick(&self.app, inputs);
            self.follow_source(r.power_online, routed);
            self.track_battery(r);
            if let Some(events) = &events {
                self.correct_stint(events);
            }
        }
        if mode == PollMode::Active {
            self.sample_telemetry(raw.as_ref());
        }
        if slow {
            self.last_slow = Some(Instant::now());
            self.slow_tick(raw.as_ref());
        }
    }

    fn battery(&mut self) -> Option<BatteryRaw> {
        let mut raw = self.wmi.as_ref().and_then(WmiReaders::battery)?;
        if raw.design_mwh == 0 {
            raw.design_mwh = self.design_mwh;
        }
        self.design_mwh = raw.design_mwh;
        Some(raw)
    }

    /// At sign-in WMI may not be up yet, and a restart of its service breaks a live connection.
    fn reconnect(&mut self, no_battery: bool) {
        if no_battery {
            self.wmi = WmiReaders::new().ok();
        } else if let Some(wmi) = &mut self.wmi
            && !wmi.dcm_available()
            && self.dcim_attempts < DCIM_ATTEMPTS
        {
            self.dcim_attempts += 1;
            wmi.connect_dcim();
        }
    }

    fn sample_telemetry(&mut self, raw: Option<&BatteryRaw>) {
        let now = platform::cpu_times();
        let load = load_between(self.cpu_prev, now);
        self.cpu_prev = now;
        let dcim = self.wmi.as_ref().and_then(WmiReaders::dcim).map(|rows| parse_dcim(&rows)).unwrap_or_default();
        let gpu = self.gpu.read();
        let battery = raw.map(battery_from_raw);
        let cpu_w = self.cpu_power.as_mut().and_then(CpuPowerReader::read);
        let (clock_mhz, limit_pct) = self.cpu_perf.as_mut().map_or((None, None), CpuPerfReader::read);
        let gpu_w = self.gpu.power_w(&gpu);
        let counters = self.counters.as_mut().map(CountersReader::read).unwrap_or_default();
        if self.last_drive_info.is_none_or(|t| t.elapsed() >= DRIVE_INFO_INTERVAL) {
            self.last_drive_info = Some(Instant::now());
            self.drive_info = platform::storage::drives()
                .into_iter()
                .map(|d| DriveInfo { index: d.index, model: d.identity.model, temp_c: d.smart.and_then(|s| s.temp_c) })
                .collect();
        }
        let power = battery.as_ref().map(|b| {
            let (cpu_w, gpu_w) = self.power_window.align(b, cpu_w, gpu_w);
            power_flow(b, cpu_w, gpu_w, self.adapter_w)
        });
        let telemetry = Telemetry {
            ts_ms: Local::now().timestamp_millis(),
            battery,
            cpu: CpuSnapshot { load_pct: load, temp_c: dcim.cpu_c, clock_mhz, limit_pct, core_loads: counters.core_loads },
            gpu,
            fans: dcim.fans,
            mem: platform::mem(),
            dimm_c: dcim.dimm_c,
            skin_c: dcim.skin_c,
            drives: drive_snapshots(&self.drive_info, &counters.disks),
            power,
        };
        let core = self.app.state::<Core>();
        core.history.lock_ok().push(HistorySample::from(&telemetry));
        *core.telemetry.lock_ok() = Some(telemetry.clone());
        let state = core.update(|s| s.battery = telemetry.battery.clone());
        crate::tray::refresh(&self.app, &state, telemetry.cpu.temp_c);
        let _ = self.app.emit("telemetry", &telemetry);
    }

    fn slow_tick(&mut self, raw: Option<&BatteryRaw>) {
        let core = self.app.state::<Core>();
        let before = core.state();
        let battery = raw.map(battery_from_raw);
        if let Some(b) = &battery
            && let (Some(full_mwh), Some(design_mwh)) = (b.full_mwh, b.design_mwh)
        {
            let entry = HealthEntry { date: Local::now().date_naive(), full_mwh, design_mwh, cycles: b.cycles };
            let _ = core.health.lock_ok().record(entry);
        }
        self.adapter_w = self.wmi.as_ref().and_then(WmiReaders::adapter_w);
        let optimizer_running = platform::optimizer_running();
        // The user can change these in Windows at any time.
        let power_mode = platform::power_mode::get();
        let energy_saver = platform::power_mode::energy_saver();
        let nodes = platform::bluetooth::nodes();
        self.bt_connected = Some(bluetooth::names(&nodes, true));
        let peripherals = bluetooth::devices(nodes);
        self.wifi = platform::wifi::current_ssid();
        self.displays = platform::display::displays()
            .map(|all| all.iter().filter(|d| d.connection != Connection::Internal).count() as u32);
        for d in self.low_peripherals.check(&peripherals) {
            self.warn_low(d);
        }
        let wmi = self.wmi.is_some();
        let dcm = self.wmi.as_ref().is_some_and(WmiReaders::dcm_available);
        let after = core.update(|s| {
            s.battery = battery;
            s.availability.wmi = wmi;
            s.availability.dcm = dcm;
            s.availability.optimizer_running = optimizer_running;
            s.peripherals = peripherals;
            s.power_mode = power_mode;
            s.energy_saver = energy_saver;
        });
        crate::tray::refresh(&self.app, &after, None);
        if after.availability != before.availability
            || after.peripherals != before.peripherals
            || after.power_mode != before.power_mode
            || after.energy_saver != before.energy_saver
        {
            let _ = self.app.emit("state-changed", &after);
        }
    }

    /// Windows brings back its own power mode for the new source on plug in or out; with the
    /// modes matched, set the one that goes with the thermal mode again. Unless a routine that
    /// just ran sets the power mode itself.
    fn follow_source(&mut self, on_ac: bool, routed: bool) {
        let core = self.app.state::<Core>();
        let matched = core.config.lock_ok().match_power_mode;
        if self.source.observe(on_ac, matched, core.state().thermal).is_none() || routed {
            return;
        }
        let app = self.app.clone();
        std::thread::spawn(move || {
            // Let Windows finish its own switch first, or it lands on top of ours.
            std::thread::sleep(Duration::from_secs(2));
            crate::commands::sync_power_mode(&app, &app.state::<Core>());
        });
    }

    /// Since when the laptop runs on battery.
    fn track_battery(&mut self, r: &BatteryRaw) {
        if self.on_ac != Some(r.power_online) {
            let core = self.app.state::<Core>();
            let now = Local::now().timestamp_millis();
            let battery = battery_from_raw(r);
            let stint = match self.on_ac {
                _ if r.power_online => None,
                None => Some(self.startup_stint),
                Some(_) => Some(BatteryStint { since_ms: now, since_pct: battery.percent }),
            };
            self.on_ac = Some(r.power_online);
            let state = core.update(|s| s.on_battery_since = stint);
            let _ = self.app.emit("state-changed", &state);
        }
    }

    /// A charge while the laptop slept started a new stint that no tick saw.
    fn correct_stint(&self, events: &[PowerSourceEvent]) {
        let core = self.app.state::<Core>();
        let Some(known) = core.state().on_battery_since else { return };
        let stint = power_source::stint_after_gap(known, events.first());
        if stint != known {
            let state = core.update(|s| s.on_battery_since = Some(stint));
            let _ = self.app.emit("state-changed", &state);
        }
    }

    fn warn_low(&self, d: &BtDevice) {
        let body = format!("{}% left. Charge it soon.", d.battery_pct);
        if let Err(e) = self.app.notification().builder().title(format!("{} is running low", d.name)).body(body).show() {
            eprintln!("poller: notification failed: {e}");
        }
    }

    /// Reads the BIOS modes off the poller thread: the cctk process takes ~7 s, which would
    /// otherwise freeze the 1 s telemetry stream.
    fn spawn_bios_read(&self) {
        let app = self.app.clone();
        let ready = self.bios_ready.clone();
        std::thread::spawn(move || {
            let core = app.state::<Core>();
            if core.cctk.is_some() {
                for attempt in 1.. {
                    let before = core.state();
                    let after = core.refresh_bios();
                    crate::tray::refresh(&app, &after, None);
                    if after.active_profile != before.active_profile || after.thermal != before.thermal {
                        let _ = app.emit("state-changed", &after);
                    }
                    if !bios_retry(attempt, after.charge.is_some() || after.thermal.is_some()) {
                        break;
                    }
                    std::thread::sleep(BIOS_RETRY);
                }
            }
            ready.store(true, Ordering::Release);
            core.wake_poller();
        });
    }
}

/// The latest plug-ins and unplugs, newest first; empty if the log can't be read.
fn power_source_events() -> Vec<PowerSourceEvent> {
    let xpath = format!("*[System[Provider[@Name='{POWER_PROVIDER}'] and (EventID={POWER_SOURCE_EVENT})]]");
    let events = platform::event_log::query("System", &xpath, 20).unwrap_or_default();
    events.iter().filter_map(|xml| power_source::power_source_event(xml)).collect()
}

fn last_unplug(events: &[PowerSourceEvent]) -> Option<NaiveDateTime> {
    let at_ms = events.iter().find(|e| !e.ac_online)?.at_ms;
    DateTime::from_timestamp_millis(at_ms).map(|t| t.with_timezone(&Local).naive_local())
}

/// cctk reads go through Dell's SMBIOS calls, which freeze every core for milliseconds at a time
/// over several seconds: the touchpad lags. So a read is repeated only if it brought nothing.
fn bios_retry(attempt: u32, read: bool) -> bool {
    !read && attempt < BIOS_ATTEMPTS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bios_is_never_re_read_once_read() {
        // A cctk read stalls every core for seconds (Dell SMIs), which lags the touchpad.
        assert!(!bios_retry(1, true));
    }

    #[test]
    fn a_failed_bios_read_is_repeated_a_few_times() {
        assert!(bios_retry(1, false));
        assert!(bios_retry(2, false));
        assert!(!bios_retry(3, false));
    }

    #[test]
    fn last_unplug_skips_newer_plug_ins() {
        let event = |at_ms, ac_online| PowerSourceEvent { at_ms, ac_online, pct: None };
        let local = |ms| DateTime::from_timestamp_millis(ms).unwrap().with_timezone(&Local).naive_local();
        assert_eq!(last_unplug(&[event(9000, true), event(5000, false), event(1000, false)]), Some(local(5000)));
        assert_eq!(last_unplug(&[event(9000, true)]), None);
    }
}
