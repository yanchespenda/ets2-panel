# ETS2 Panel

A button panel and speedometer for Euro Truck Simulator 2 and American Truck
Simulator on your phone or tablet. It opens in the browser, so you do not have to
install anything on the phone; there is an optional [Android app](#android-app).

- **Speedometer:** looks like the digital instrument cluster of the truck you drive:
  Scania, Volvo, DAF, MAN, Mercedes, Renault or Iveco. Tap a light to switch it
- **Controls:** cruise control, retarder, engine brake, air suspension, lights and
  more. Buttons light up to match the truck
- **Sliders:** gradual throttle, brake, clutch or trailer brake, if you add them
- **Customisable:** arrange your own tabs and buttons with an editor in the browser

> **Status:** in development. `direct` works in the real ETS2 with the first set of
> buttons; the ones added later have only been tested with a stand-in for the game.
> See phase 5 in [PLAN.md](PLAN.md) (in Indonesian).

## Installation

You need 64-bit Windows 10 or 11 and ETS2 or ATS. The phone has to be on the same
Wi-Fi network as the PC.

1. Download the zip from [Releases](https://github.com/yanchespenda/ets2-panel/releases)
   and extract it to a permanent folder, such as `C:\ets2-panel`. `unstable` is the
   latest build of `main`.
2. Close the game, open a terminal in that folder and run:

   ```
   .\ets2-panel.exe setup
   ```

   Choose how buttons reach the game (see below). Setup finds the game through
   Steam and installs the plugin, in both ETS2 and ATS if you have both.
3. Run `ets2-panel.exe`. Scan the QR code it shows, or open the address on your
   phone.
4. Start the game. With `direct`, the buttons work right away. The other options
   need [binding](#binding-the-buttons) first.

To check the connection, setup waits for the game up to three times ten seconds. Switch
to the game and get in a truck during that time.

### Updating

Close the game and the panel, extract the new zip to a new folder and run `setup`
again, so that the game gets the new plugin too. To keep your own tabs and buttons,
copy your `panel.toml` from the old folder first; without it you get the new default
ones.

## Speedometer

The panel picks the cluster by the brand of your truck and changes it when you switch
trucks. It shows the newest digital cluster of that brand, also in an older truck that
has round gauges in the game. The drawings follow photos of the real screens but are
not exact copies. Other brands, and all trucks in ATS, get a general design.

The electric trucks (Scania S BEV, DAF XF Electric and Renault E-Tech T) have a cluster
of their own, with the battery and a scale from charging to full power. The game does
not send the power, so the panel estimates it from the throttle, brake and retarder.

The lights at the top are buttons: indicators, parking lights, low and high beam,
hazard lights, beacon, parking brake, engine brake, retarder down and up, cruise
control and diff lock. They need the button with the same `id` in `panel.toml`; the
default one has them all. Like the real screen, the cluster is dark while the truck's
electricity is off.

## Android app

The app shows the same panel as the browser. It also finds your PC by itself, keeps
the screen on and uses the whole screen. It needs Android 8 or later.

1. Download `ets2-panel-...-android.apk` from
   [Releases](https://github.com/yanchespenda/ets2-panel/releases) on your phone and
   open it. Android asks you to allow installing apps from your browser.
2. Start `ets2-panel.exe` on the PC, open the app and tap your PC. It remembers the
   PC; the back button returns to the list.

Buttons and tabs come from the PC, so the app does not need an update when you change
them. If Android refuses to install a newer version of the app, uninstall the old one
first.

## How buttons reach the game

| `backend` | Advantages | Drawbacks |
|---|---|---|
| `direct` (recommended) | No binding, no driver, no clashes with the keyboard | Only functions the game supports this way |
| `scs` | Can be bound to any function in the game | You bind the buttons yourself |
| `keyboard` | Some buttons work right away with the default ETS2 keys | Keys go to whichever window is active |
| `vjoy` | Looks like a normal joystick | Needs a third-party driver, and you bind the buttons yourself |

Speed, lights and other status always come from the plugin, whichever you choose.
To switch, run `setup` again or change `backend` in `panel.toml`.

## Binding the buttons

Not needed for `direct`. For `scs` and `vjoy`: open the controls menu in the game,
pick the function, then press the button on your phone. With `scs`, the device is
called "ETS2 Panel". For `keyboard`, buttons with an empty "Keyboard" column need a
key first.

The function names below are those in `controls.sii`; the game's menu may word them
differently.

| Button | Tab | Label | Game function | Keyboard |
|---|---|---|---|---|
| 01 | Brakes | Retarder + | `retarderup` | `;` |
| 02 | Brakes | Retarder − | `retarderdown` | `'` |
| 03 | Brakes | Engine brake | `engbraketog` | `b` |
| 04 | Cruise | Cruise | `cruiectrl` | `c` |
| 05 | Cruise | Cruise + | `cruiectrlinc` |  |
| 06 | Cruise | Cruise − | `cruiectrldec` |  |
| 07 | Cruise | Resume | `cruiectrlres` |  |
| 08 | Cruise | Change mode | `accmode` |  |
| 09 | Brakes | Engine brake + | `engbrakeup` |  |
| 10 | Brakes | Engine brake − | `engbrakedwn` |  |
| 11 | Brakes | Parking brake | `parkingbrake` | `space` |
| 12 | Brakes | Trailer brake (hold) | `trailerbrake` |  |
| 13 | Suspension | Front up | `frontsuspup` |  |
| 14 | Suspension | Front down | `frontsuspdwn` |  |
| 15 | Suspension | Rear up | `rearsuspup` |  |
| 16 | Suspension | Rear down | `rearsuspdwn` |  |
| 17 | Suspension | Reset height | `suspreset` |  |
| 18 | Suspension | Truck lift axle | `liftaxle` | `u` |
| 19 | Suspension | Trailer lift axle | `liftaxlet` |  |
| 20 | Lights | Low beam | `light` | `l` |
| 21 | Lights | Parking lights | `lightpark` |  |
| 22 | Lights | High beam | `hblight` | `k` |
| 23 | Lights | Beacon | `beacon` | `o` |
| 24 | Lights | Hazard lights | `flasher4way` | `f` |
| 25 | Lights | Left indicator | `lblinker` | `[` |
| 26 | Lights | Right indicator | `rblinker` | `]` |
| 27 | Vehicle | Wipers + | `wipers` | `p` |
| 28 | Vehicle | Engine | `engine` | `e` |
| 29 | Vehicle | Electricity | `engineelect` |  |
| 30 | Vehicle | Diff lock | `diflock` | `v` |
| 31 | Assistants | Lane keeping | `laneassist` |  |
| 32 | Interior | Open left window | `lwinopen` |  |
| 33 | Interior | Close left window | `lwinclose` |  |
| 34 | Interior | Open right window | `rwinopen` |  |
| 35 | Interior | Close right window | `rwinclose` |  |
| 36 | HUD | On-screen mirrors | `showmirrors` | `f2` |
| 37 | Lights | Flash high beam | `lighthorn` | `j` |
| 38 | Lights | Interior lights | `cabinlight` |  |
| 39 | Vehicle | Hand brake (hold) | `handbrake` |  |
| 40 | Vehicle | Wipers off | `wipers0` |  |
| 41 | Vehicle | Wipers − | `wipersback` |  |
| 42 | Vehicle | Horn | `horn` | `h` |
| 43 | Vehicle | Air horn | `airhorn` | `n` |
| 44 | Assistants | Lane assistant mode | `laneassmode` |  |
| 45 | Assistants | Emergency brake | `embrake` |  |
| 46 | Assistants | Automatic engine brake | `engbrakeauto` |  |
| 47 | Assistants | Automatic retarder | `retarderauto` |  |
| 48 | Assistants | Engine brake (hold) | `motorbrake` | `b` |
| 49 | Gearbox | Drive | `geardrive` |  |
| 50 | Gearbox | Neutral | `gear0` |  |
| 51 | Gearbox | Reverse | `gearreverse` |  |
| 52 | Gearbox | Automatic / sequential | `transemi` |  |
| 53 | Gearbox | Gear up | `gearup` | `shift` |
| 54 | Gearbox | Gear down | `geardown` | `ctrl` |
| 55 | Gearbox | Adaptive mode | `tranpwrmode` |  |
| 56 | Gearbox | Gear up hint | `gearuphint` |  |
| 57 | Gearbox | Gear down hint | `geardownhint` |  |
| 58 | Trailer | Attach / detach | `attach` | `t` |
| 59 | Trailer | Trailer up | `trlrsuspup` |  |
| 60 | Trailer | Trailer down | `trlrsuspdwn` |  |
| 61 | Trailer | Manual axle adjustment | `slideaxleman` |  |
| 62 | Trailer | Slide axle forward | `slideaxlefwd` |  |
| 63 | Trailer | Slide axle back | `slideaxlebwd` |  |
| 64 | Interior | Raise left blind | `winlshadeup` |  |
| 65 | Interior | Lower left blind | `winlshadedwn` |  |
| 66 | Interior | Raise right blind | `winrshadeup` |  |
| 67 | Interior | Lower right blind | `winrshadedwn` |  |
| 68 | Interior | Entrance doors | `entrdoors` |  |
| 69 | Interior | Dashboard display | `display` | `i` |
| 70 | Interior | Infotainment | `infotainment` |  |
| 71 | Interior | Parking camera | `parking_cams` |  |
| 72 | Interior | Navigation zoom | `dashmapzoom` |  |
| 73 | Interior | Trip reset | `tripreset` |  |
| 74 | HUD | Quick info | `advmouse` | `f1` |
| 75 | HUD | Show / hide widgets | `showhud` | `f3` |
| 76 | HUD | Vehicle adjustment | `adjuster` | `f4` |
| 77 | HUD | Services | `services` | `f7` |
| 78 | HUD | Widget options | `advoptions` | `f6` |
| 79 | HUD | Navigation zoom in | `advzoomin` |  |
| 80 | HUD | Navigation zoom out | `advzoomout` | `f5` |
| 81 | HUD | Destination mode | `advetamode` |  |
| 82 | HUD | Assistant action 1 | `assistact1` | `1` |
| 83 | HUD | Assistant action 2 | `assistact2` | `2` |
| 84 | HUD | Assistant action 3 | `assistact3` | `3` |
| 85 | HUD | Assistant action 4 | `assistact4` | `4` |
| 86 | HUD | Assistant action 5 | `assistact5` | `5` |
| 87 | HUD | Assistant action 6 | `assistact6` | `6` |

## Changing the panel

On the PC that runs `ets2-panel`, open <http://localhost:25800/edit>. There you can
add, change, drag and delete buttons and tabs. Once saved, the panel on your phone
changes right away. The previous version is kept as `panel.toml.bak`.

The editor deliberately does not open on a phone or another PC, because the panel
has no password.

### Sliders

On a tab of the "Button grid" type, "+ Slider" adds a slider for the throttle, brake,
clutch or trailer brake. Drag sideways on it; touching it does not change the value.
Choose whether it goes back to zero when you let go or stays where it is.

Every slider goes back to zero when the phone disconnects, the panel is closed or
`ets2-panel` stops. With `vjoy` there is one exception: if `ets2-panel` is killed or
crashes, Windows keeps the last position until you start it again. Do not use a
throttle slider with `vjoy`.

Sliders do not work with the `keyboard` backend. With `scs` and `vjoy`, bind the axis
in the game's controls menu.

### Other settings

Other settings, such as `backend` and the address, are in `panel.toml` next to
`ets2-panel.exe`. Restart after changing them. Each setting is explained in the
file. If something in it is wrong, the message at start says what to fix. Delete
the file to go back to the defaults.

## Troubleshooting

Start with `ets2-panel.exe doctor` while the game is running and the panel is closed.

**The phone cannot open the address**

- Check that the phone is on the same Wi-Fi, not on mobile data or a guest network.
- The first time it runs, Windows asks for permission in the firewall. If you
  refused, open a terminal as administrator and run:

  ```
  netsh advfirewall firewall add rule name="ETS2 Panel" dir=in action=allow protocol=TCP localport=25800 profile=private
  netsh advfirewall firewall add rule name="ETS2 Panel search" dir=in action=allow protocol=UDP localport=25800 profile=private
  ```

  The second one lets the Android app find the PC. These rules only apply if your network is set to "Private" in Windows. Also delete
  the block rule for `ets2-panel.exe` that refusing created, in Windows Defender
  Firewall, because block rules take priority.
- With a VPN or several networks, the printed address can be the wrong one. Find
  the right IPv4 address with `ipconfig`.

**The Android app does not find the PC**

- Some routers block this search, often on guest networks. Type the address that
  `ets2-panel` shows instead.

**The panel looks cramped in the Android app**

- Update "Android System WebView" and Chrome in the Play Store.

**The speedometer does not look like my truck**

- Run `setup` again after updating: an older plugin does not send the brand or series.
- The start screen shows the truck the game reports. Switch the truck's electricity
  off and the speedometer shows its id too, such as `scania.s_2016`; include it when
  you report a wrong cluster.

**The panel says "No game"**

- Check that the plugin is installed: `ets2-panel.exe plugin status`.
- Look for `[ets2-panel]` in `Documents\Euro Truck Simulator 2\game.log.txt` (or
  `American Truck Simulator`).

**Buttons do nothing in the game**

- `direct`: look for `direct device ready` in `game.log.txt`. If it says
  `registration failed` instead, use `scs` and bind the buttons.
- `scs` and `vjoy`: check that the buttons are bound.
- `keyboard`: the game window has to be active. If the game runs as administrator,
  run `ets2-panel.exe` as administrator too.

**The wipers do not turn off**

"Wipers +" only goes up a step, as in the game. Use "Wipers off", or "Wipers −" to go
down a step.

**A button for something new does nothing**

Interior lights, sun blinds, entrance doors and the parking camera need a recent
version of the game, and some only work in certain trucks.

**Suspension height or adaptive cruise mode is wrong**

The game does not report either, so the panel counts your presses. Use "Reset
height" and "Mark as off" to line them up again.

## Security

The panel has no password: anyone on the same network can open it and press
buttons, but not change them. Use it on your home network. To keep it to your own
PC, set `listen = "127.0.0.1:25800"`.

Whether TruckersMP allows this plugin has not been checked. Find out before using
it online.

## Uninstalling

```
.\ets2-panel.exe uninstall
```

Then delete the folder. If vJoy was installed and no other program needs it, remove
"vJoy Device Driver" in Settings > Apps.

## Development

You need Rust. Everything except the Windows-only parts runs on Linux with a
stand-in for the game:

```
cargo run --release -p ets2-panel
cargo run --release -p ets2-panel-plugin --example fakegame -- 300
cargo test --workspace
```

The Android app is in `android/` and needs JDK 17 or later, the Android SDK and
Gradle 9.5 or later: `gradle -p android assembleRelease`. For builds that can update
each other, set the repository secrets `ANDROID_KEYSTORE` (a PKCS12 file in base64,
with the key `ets2-panel`) and `ANDROID_KEYSTORE_PASSWORD`.

The architecture and research are in [RND.md](RND.md) and the plan is in
[PLAN.md](PLAN.md), both in Indonesian. Every push to `main` publishes the
`unstable` release; a `v*` tag publishes a stable one. The version in `Cargo.toml`
must match the tag.

## License

[MIT](LICENSE)
