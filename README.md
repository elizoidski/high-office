# High Office: The Mancave Ladder

A satirical cartoon fighting game written in Rust, with 3D stages. Climb a ladder of 20 caricatured world leaders inside a man cave the size of a parking garage. It runs in the browser (WebAssembly) and as a Windows program, from the same code.

**Play it:** https://elizoidski.github.io/high-office/

**The Garage (chill mode, no fighting):** https://elizoidski.github.io/high-office/#garage

This is a parody. It's cartoon slapstick with adult cannabis, alcohol and drug humour. The Garage has strong pulsing visuals; turn on "Reduced flashing" in its menu if that bothers you.

## Controls

| Key | Action |
|---|---|
| A / D or arrows | Move |
| W / Space | Jump |
| S | Crouch |
| J / K | Punch / kick |
| L (hold) | Block |
| U, S+U | Specials |
| I | Super (full meter) |
| O | Throw |
| E | Use item |
| Tab | Move list |
| M | Sound on / off |
| Esc | Pause |

Tap forward twice to dash, and keep it held to run. Strings branch: mix J and K, add S for launchers and sweeps, then hold W after a launcher to chase. The move list (Tab) has every route.

Gamepads work too, and touchscreens get on-screen buttons. The browser needs WebGL 2.

If the game runs slowly, change GRAPHICS on the title menu: AUTO 3D adjusts itself, LIGHT 3D is easier on older machines, and CLASSIC FLAT is the original 2D look.

## The Garage

A 3D hangout with no fighting. Walk with WASD, look with the mouse, and press E or click to use what you're looking at. Hold the button and let go to aim and throw. Q stops what you're doing, and Esc opens the menu.

There's pool, darts, hoops, a heavy bag, two arcade cabinets, a beat machine that plays your loop on the speakers, a car to take out on the street, a remote-control monster truck with ramps, a telescope, marshmallows, fireworks, a party and a dog named Veto who plays fetch. There are 15 trophies and 10 hidden lighters. The whiteboard by the pool table keeps the list.

## LAN 2-player

This doesn't work on the website. On Windows, either build the Rust program, or download the code and run `Start LAN Server.cmd`, which uses the original JavaScript version.

## Building

- Windows program: `rust/build.ps1`
- Browser version: `rust/build-web.ps1` (writes the two `web/high_office*` files; the script lists what to install first)
- Tests: `cargo test` in `rust/` plays real fights and garage games with real button presses

The website serves the built files in `web/`, so rebuild and commit them along with any change to the source.

## What's here

- `rust/`: the game. `src/desktop.rs` is the Windows front end, `src/web.rs` the browser one, `src/set3d/` the 3D renderer, `src/garage/` The Garage, `src/reel.rs` the title film
- `index.html`, `web/`: the web page and the built game
- `classic/`: the original JavaScript version
- `lan/`: LAN server for the JavaScript version

Fonts: Bungee and Barlow Semi Condensed, under the SIL Open Font License (`rust/assets/FONTS-LICENSE.txt`).
