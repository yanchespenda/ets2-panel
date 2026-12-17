# ETS2 Panel

A button panel and speedometer for Euro Truck Simulator 2 and American Truck
Simulator on your phone or tablet. It opens in the browser, so you do not have to
install anything on the phone; there is an optional [Android app](#android-app).

- **Speedometer:** speed, gear, RPM, fuel, speed limit and warning lights
- **Controls:** cruise control, retarder, engine brake, air suspension, lights and
  more. Buttons light up to match the truck
- **Sliders:** gradual throttle, brake, clutch or trailer brake, if you add them
- **Customisable:** arrange your own tabs and buttons with an editor in the browser

> **Status:** in development. Tested with a stand-in for the game, not yet in the
> real one. See phase 5 in [PLAN.md](PLAN.md) (in Indonesian).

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
| 27 | Lights | Wipers | `wipers` | `p` |
| 28 | Other | Engine | `engine` | `e` |
| 29 | Other | Electricity | `engineelect` |  |
| 30 | Other | Diff lock | `diflock` | `v` |
| 31 | Other | Lane assist | `laneassist` |  |
| 32 | Other | Open left window | `lwinopen` |  |
| 33 | Other | Close left window | `lwinclose` |  |
| 34 | Other | Open right window | `rwinopen` |  |
| 35 | Other | Close right window | `rwinclose` |  |
| 36 | Other | On-screen mirrors | `showmirrors` | `f2` |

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
