# VEYRA on Windows 11

The centered bar uses 40 DIP translucent islands with 8 DIP gaps. Icons come from Windows and installed applications. The four-dot launcher is drawn directly. JetBrains Mono Medium is embedded as a private GDI+ family. Most captions use 10–13 DIP. The clock and section titles use larger sizes. Violet marks selection and active controls. High contrast and reduced motion follow Windows preferences.

| Surface | Logical size | Origin |
| --- | --- | --- |
| Home | 456 × 796 | Clock or center pill |
| Quick settings | 384 × 460 | Network, volume and battery group |
| Apps | 640 × 604 | Four dots |
| Weather | 400 × 376 | Cloud |
| System | 400 × 350 | CPU, memory or disk |
| Workspaces | 320 × 282 | Profile |
| Options | 344 × 220 | Gear or context click |

The bottom edge is the default in every new profile. Center each panel on the initiating hit rectangle with a 20 DIP vertical gap, clamp it inside the monitor work area and scale down as needed. The optional top edge mirrors placement below the bar. Only one panel is active per monitor. Drawing the bar in a larger surface must preserve its screen coordinates.

The renderer composites translucent gradients and fine borders over the user's desktop. It does not capture wallpaper or apply a live blur. Idle media, empty history, unsupported hardware and disabled weather have explicit states. [Native captures](screens) use safe mode so personal data is excluded.
