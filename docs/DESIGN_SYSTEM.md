# VEYRA Classic on Windows 11

> This document covers the original Classic workspace and optional Modules. VEYRA Native has a [separate implementation and data directory](https://github.com/AksAad/Veyra/blob/main/native/START-HERE.txt).

The centered bar uses 34.4 DIP translucent islands with roughly 9.5 DIP corners and 6.9 DIP gaps. Icons come from Windows and installed applications. The four-dot launcher is drawn directly. GDI+ renders installed Futura variants with grayscale antialiasing. Alternatives include Century Gothic, Tw Cen MT and Segoe UI. Captions use approximately 12–15 DIP. Labels, readouts and headings use selective bold weights. Hover lifts the central app by 8.6 DIP and grows it from 22.4 to 33.1 DIP. Immediate neighbors follow at 28% strength with stable hit rectangles. The clock and section titles use larger sizes. Violet marks selection and active controls. High contrast and reduced motion follow Windows preferences.

| Surface | Logical size | Origin |
| --- | --- | --- |
| Home | 456 × 796 | Clock or center pill |
| Quick settings | 384 × 460 | Network, volume and battery group |
| Apps | 640 × 604 | Four dots |
| Weather | 400 × 376 | Cloud |
| System | 400 × 350 | CPU, memory or disk |
| Workspaces | 320 × 282 | Profile |
| Customize | 400 × 518 | Gear, Quick settings or context click |
| Get started | 430 × 554 | Help or F1 |
| Clipboard | 456 × 498 | Stash, Customize or launcher |
| City picker | 400 × 430 | Weather |

The bottom edge is the default in every new profile. Center each panel on the initiating hit rectangle with a 20 DIP vertical gap, clamp it inside the monitor work area and scale down as needed. The optional top edge mirrors placement below the bar. Only one panel is active per monitor. Drawing the bar in a larger surface must preserve its screen coordinates.

The renderer composites translucent gradients and fine borders over the user's desktop. Windows Composition draws live glass beneath the foreground without capturing wallpaper. If unavailable, only the translucent foreground is shown. Idle media, empty history, unsupported hardware and disabled weather have explicit states. [Native captures](screens) use safe mode so personal data is excluded.
