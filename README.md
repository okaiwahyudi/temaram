# Temaram: dim your monitor when sRGB mode locks the brightness

**English** · [Bahasa Indonesia](README.id.md)

Some monitors grey out the brightness setting in sRGB mode. Temaram is a small Windows tray app that adds the missing slider, so you can stay in sRGB and still lower the light.

[**Download for Windows**](https://github.com/okaiwahyudi/temaram/releases/latest)

![Temaram panel with brightness, warm mode and schedule](docs/temaram.png)

## What it does

- **One brightness slider**, from 100% down to 20%.
- **Warm mode** for the evening, with its own strength.
- **Night schedule** that dims slowly over 10 minutes.
- **Three presets** (Work, Movie, Night) in one click.
- **Several monitors:** choose which ones are dimmed, or keep only the screen you are using bright.
- **Shortcuts:** Ctrl + Alt + Page Up / Page Down.
- Two layouts, light and dark, in English and Indonesian.

No account, no ads, and it never connects to the internet.

## Get started

1. Download `Setup.Temaram.….exe` from [Releases](https://github.com/okaiwahyudi/temaram/releases/latest) and run it.
2. Click the sunset icon next to the clock.
3. Drag the slider.

The setup file isn't code-signed, so Windows may show a SmartScreen warning. Click **More info → Run anyway**, or build it yourself.

## How it works

sRGB mode locks the settings inside the monitor. Temaram doesn't touch them. It darkens the picture in Windows, before it is sent to the monitor.

- **From 100% to 50%** it lowers the Windows color table. Red, green and blue go down together, so the colors don't shift. Warm mode lowers blue further.
- **Below 50%** Windows refuses a darker table, so a transparent black layer does the rest. Mouse clicks pass through it.

## Is it heavy?

No. Measured on the developer's PC with two monitors, while Temaram was sitting in the tray:

| | Result |
| --- | --- |
| Processor | 0% over 20 seconds; 2.3 seconds in total over 3 hours |
| Graphics card | 0% |
| Memory | About 35 MB |
| App size | 388 KB |

The effect on game frame rates hasn't been measured.

## Good to know

- Temaram darkens the picture, not the monitor's backlight. Blacks don't get deeper and the monitor doesn't use less power.
- Dimming leaves fewer shades to show. Set it back to 100% for color-critical work.
- Don't run it together with another dimmer or warm-screen app. They change the same Windows color table.
- Tested on Windows 11 with an ASUS VG279QR and a second Full HD monitor. HDR hasn't been tested.

## Build it yourself

Temaram is written in Rust with Win32 and Direct2D. Run `cargo build --release --target-dir target/rilis`, then `ISCC.exe installer/temaram.iss` with Inno Setup 6.

## License

[MIT](LICENSE). Made by Okai Wahyudi. Bug reports and ideas are welcome in [Issues](https://github.com/okaiwahyudi/temaram/issues).
