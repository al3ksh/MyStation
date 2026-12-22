# Changelog

Each release's section becomes its GitHub Release notes. `npm run release`
refuses to publish a version that has no section here.

## 1.0.0 — 2026-12-22

- Routines are dependable. A set time that passed while the laptop was off
  now waits for the Wi-Fi and the other conditions to be known instead of being
  skipped, routines keep working while a BIOS change is being written, and
  setting the clock back doesn't silence them. "Days on AC" starts over also
  when you unplug the laptop while it sleeps. A Wi-Fi network or display that
  Windows can't report for a moment no longer counts as disconnected. A change
  that shutting down cuts off is finished after the next start.
- After sign-in, the battery, BIOS modes and Dell sensors appear on their own
  when Windows or Dell's services are slow to start; before, they could stay
  empty until you restarted the app.
- The time on battery counts from the last unplugging, also after sleep.
- Start at sign-in shows Off when its task was switched off in Task
  Scheduler.
- Automation: a routine that couldn't be saved stays open with your changes.
  The name comes first in the editor, the arrows that change the order are
  always visible, and the cards say "Notify" and "Undo" in words.
- Battery profiles show their charge range and what they are for right on the
  tile, and capacity history is a line chart. The battery icon shows the
  level.
- A change to the battery profile or thermal mode shows it is still being
  written when you switch pages, and so do an update being installed and a
  BIOS setting.
- BIOS: settings with a few choices are buttons instead of a list, and one the
  BIOS didn't report says "Unknown".
- Esc closes the flyout. Memory reads as "10.0 / 32 GB", red text is easier to
  read, and pages open at the top and fit a narrow window.

## 0.9.0 — 2026-11-02

- Routines work like Samsung's: a routine can wait for several conditions at
  once (say, the office Wi-Fi and plugged in) and runs while they all hold.
  With "Undo when it ends" it puts the settings back once one stops holding.
  A time can be a stretch ("Between 09:00 and 17:00") as well as a moment
  ("At 08:00").
- A routine without conditions starts by hand: Start runs it, Stop ends it.
  A running routine shows "Running" with a Stop button; a stopped one waits
  until its conditions stop holding and come back. Switching off or deleting
  a running routine puts back what it changed.
- Automation shows each routine as a card with its conditions and what it
  changes, and edits it on one page of tiles and chips. Existing routines
  carry over as they are.
- Fixed: CPU temperature, memory, chassis and fan readings disappeared while
  the fans were stopped.

## 0.8.0 — 2026-10-28

- Performance shows the CPU's actual clock next to its load, and "Limited to
  …%" while the firmware holds the CPU below full performance.
- Battery → Health shows the time left on battery, from the average draw of
  the last five minutes since unplugging, and while charging the time to the
  charge limit (marked "may vary": charging slows near the top).
- Battery → Health shows how long the laptop has been on battery and how much
  charge it used since unplugging, e.g. "2 h 14 min, −38%".
- Sensors → Open sensor monitor: a window with every sensor in one table,
  with the current value and the min and max since it opened. It covers the
  CPU (temperature, load, clock, power and the load of each thread), the GPU
  (temperature, load, core and memory clocks, video memory used, power), the
  fans, memory, chassis, each drive (temperature, activity, read and write
  rates) and the battery (charge, charge and discharge rate, voltage,
  remaining, full and design capacity, wear level, cycles, time on battery).
  Each part has its icon, and a temperature that runs hot shows in red.
  Click a part to fold it away; the load of each thread starts folded, and
  the window remembers what you fold.
- Sensors shows the temperature of every part — CPU, GPU, memory, chassis and
  each drive — with charts of the CPU and GPU temperatures.
- Performance shows the load of each part: the CPU, the GPU with its clock and
  video memory, memory, and each drive's activity with its read and write
  rates, with charts of the CPU and GPU loads.

## 0.7.0 — 2026-10-27

- Settings → Match Windows power mode to thermal mode: Ultra Performance sets
  Windows to best performance, Optimized to balanced, Cool and Quiet to best
  power efficiency. Plugging in or out keeps the match. The row says when
  Energy Saver holds Windows at best power efficiency anyway.
- Automation is now routines, built in a wizard: when the laptop joins or
  leaves a Wi-Fi network, is plugged in or unplugged, connects or disconnects
  an external display or a Bluetooth device, drops below a battery level,
  stays plugged in for days, or at a set time on chosen days, switch the
  thermal mode, battery profile and Windows power mode, and optionally show a
  notification. When two routines switch the same setting, the higher one in
  the list wins. Your existing rules become routines.
- A routine can restore what it changed when its trigger ends: leaving the
  Wi-Fi network, unplugging, disconnecting the display or device, the battery
  back above the level, or unplugging after days on AC. A setting you changed
  by hand in between stays. Overlapping routines unwind to the state before
  the first one.
- A new version shows quietly: a link in the flyout footer and a dot next to
  Settings. Installing it stays a click in Settings.

## 0.6.0 — 2026-10-27

- A Spec page lists what the laptop has and supports: the processor, memory
  slots and modules, graphics and storage with their PCIe links, the screen,
  Wi-Fi, Bluetooth version, Thunderbolt, TPM, Secure Boot and the fingerprint
  reader. All of it is read from the laptop itself.
- Connected Bluetooth devices show their battery level under the flyout's
  sensors (mouse, keyboard, headphones and so on), and a notification says when
  one drops to 15%.
- Hardware → USB shows the speed each device runs at, and points out a USB 3
  device stuck at USB 2 speed: try another cable, or a USB 3 port. The list
  updates by itself as devices are plugged in and out.
- Hardware → Displays lists each screen with the resolution and refresh rate
  it runs at and how it's connected. It says when a monitor could run sharper
  or faster: either Windows offers the mode and it's a setting away, or the
  cable or adapter can't carry it.
- The Startup card leads with the time to the desktop and says it's from the
  last full restart. It also shows the firmware time Task Manager calls BIOS
  time, and explains that with fast startup on, a shutdown and power-on isn't
  timed by Windows.

## 0.5.2 — 2026-10-18

- The Power page shows where the power goes. On battery: the CPU, the NVIDIA
  GPU and the rest of the laptop (screen, SSD, Wi-Fi), adding up to the total
  drain. On AC: the CPU, the GPU, the power going into the battery and the
  adapter's rating.

## 0.5.1 — 2026-10-16

- The touchpad no longer lags every 30 seconds. The app used to re-read the
  BIOS that often, and each read froze the CPU for a few seconds. It now
  reads the BIOS once at startup.

## 0.5.0 — 2026-10-13

- The app is now MyStation, and takes the name of the laptop it runs on:
  MyPrecision, MyXPS or MyLatitude. Updating from MyPrecision moves the
  sign-in task over and removes the old install. Settings and history are
  kept.
- A strict content security policy: the app loads nothing but its own code.

## 0.4.0 — 2026-10-12

- Battery profiles are now called Desk and Remote.
- Choose integrated or NVIDIA graphics per app on the Power page.
- The tray icon shows up reliably after boot.
- Fixes to the flyout strip, sensor dot spacing and the thermal tile label.

## 0.3.0 — 2026-10-09

- Hardware page: drive health and wear forecast, startup apps and boot
  times, and USB devices with the battery draw each one adds.
- Power page: which apps keep the NVIDIA GPU awake, battery use by app and
  sleep drain.
- BIOS settings page through Dell Command | Configure.
- Links to the Dell Command downloads when they are missing.
- The tray flyout opens at once.

## 0.2.0 — 2026-10-09

- Thermal mode by power source, a battery profile schedule and protection
  when the laptop stays plugged in for a long time.
- Open the Dell warranty and support page for the service tag.
- Windows show only once their data has loaded, so content no longer pops in.

## 0.1.0 — 2026-10-09

- First release: tray flyout and full window with battery charge limits,
  thermal modes, battery health and charts, and signed in-app updates.
