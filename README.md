# dualsenseX-linux

`dualsenseX-linux` is a Rust-based project for Linux originally created to capture telemetry data from Assetto Corsa Rally and use that information to drive adaptive trigger effects on a DualSense controller through `dualsensectl`.

## Purpose

- Collect racing telemetry from Assetto Corsa Rally.
- Translate telemetry into adaptive trigger feedback for the DualSense controller.
- Improve immersion by making controller triggers react dynamically to in-game events.

## What it does today

- Listens for telemetry or controller input relevant to racing simulation.
- Sends adaptive trigger commands to DualSense via `dualsensectl`.
- Provides a foundation for more advanced DualSense integration.

## Roadmap

### Short term

- Polish the Assetto Corsa Rally telemetry integration on Linux.
- Improve stability and configuration for adaptive trigger effects.
- Add clearer docs and usage examples.

### Medium term

- Build a DSX-style app experience.
- Add a user interface to monitor controller state and telemetry in real time.
- Support profiles and presets for different games.
- Add controls for customizing trigger, rumble, and lightbar behavior.

### Long term

- Expand support to additional racing and simulation titles.
- Add advanced controller diagnostics and monitoring.
- Turn `dualsenseX` into a full controller utility for DualSense users on Linux.

## Notes

- The project is mostly done with claude and copilot, as im not as knowledgeable in this area, but its something i have passion for and wanted to at least try to make, as i didnt found an alternative to DSX on Linux. It's still evolving and is currently focused more on using telemetry data to enhance DualSense adaptive triggers.
- Future versions aim to become a broader DualSense application with real-time monitoring, profiles, and cross-game support.
- It's my personal project, so I don't yet plan to make a release usable on other machines as I'm still figuring out how the HID side works and how to implement an out-of-the-box experience. It requires more knowledge on Proton environments and better user-friendly setup, since I currently launch a bridge app inside the ACR Steam Proton environment manually to read game memory and send it to dualsenseX.

## Thanks / Inspiration

- Inspired by the original DualSenseX project: [Paliverse/DualSenseX](https://github.com/Paliverse/DualSenseX).
- Thanks to the RacingOverlay project: [LuizZak/RacingOverlay](https://github.com/LuizZak/RacingOverlay) for telemetry and overlay ideas.
- This project builds on community work around DualSense adaptive triggers, controller monitoring, and Linux game integration.

