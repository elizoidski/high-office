# High Office: The Mancave Ladder

A satirical cartoon fighting game written in Rust. Climb a ladder of 20 caricatured world leaders inside a man cave the size of a parking garage. It runs in the browser (WebAssembly) and as a Windows program, from the same code.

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

Gamepads work too, and touchscreens get on-screen buttons. The Garage lists its own controls on its menu. The browser needs WebGL 2.

## LAN 2-player

This doesn't work on the website. On Windows, either build the Rust program, or download the code and run `Start LAN Server.cmd`, which uses the original JavaScript version.

## Building

- Windows program: `rust/build.ps1`
- Browser version: `rust/build-web.ps1` (writes the two `web/high_office*` files; the script lists what to install first)

## What's here

- `rust/`: the game. `src/desktop.rs` is the Windows front end, `src/web.rs` the browser one
- `index.html`, `web/`: the web page and the built game
- `classic/`: the original JavaScript version
- `lan/`: LAN server for the JavaScript version

Fonts: Bungee and Barlow Semi Condensed, under the SIL Open Font License (`rust/assets/FONTS-LICENSE.txt`).
