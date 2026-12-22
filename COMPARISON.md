# Archived comparison at 1440p

These measurements compare **VODKA 0.8.1 and Patch 0.8.1.1**. See the [0.9.0 gallery](README.md#new-in-090) for the current interface.

![VODKA and Vodka Patch at the same viewport scale](previews/comparison.png)

Both columns use a 2560 × 1440 viewport at 100% in each menu. Each image is a **UI test render** with sample data. The neutral background shows where the panel would sit. Frame rates, settings and hardware readings are illustrative.

| View | VODKA 0.8.1 | Vodka Patch 0.8.1.1 |
| --- | --- | --- |
| F10 | [1696 × 1008, centered](previews/native-f10-fg.png) | [902 × 722, movable](previews/match81.png) |
| F9 compact | [358 × 230, includes frame-time graph](previews/native-f9-compact.png) | [522 × 26, single line](previews/mini.png) |
| F9 detailed | [404 × 820](previews/native-f9-full.png) | [410 × 308](previews/full.png) |

**Where the stock layout helps.** It puts the VRAM breakdown, explanations and generation status in view together. The compact HUD includes a graph. Its large labels are easier to read from a couch. Stock VODKA already offers scaling, opacity and four corner positions for F9.

**Where the alternative helps.** F10 can sit to one side while the player compares changes in the center of the picture. Direct choice buttons, an RU/EN switch, [inline search](previews/search81.png) and named profiles reduce trips through the tabs. The compact strip is wider but much shorter. The graph stays in the detailed view. The extra Windows helper and smaller text are trade-offs.

## Changes since Patch 0.8.1

At 1440p, the movable F10 panel went from 1407 × 1016 to 902 × 722 at the default scale. The detailed F9 view went from 358 × 574 to 410 × 308. It takes up 52 more pixels horizontally and 266 fewer vertically. The 12-second frame-time graph is still visible. [Previous layout](https://github.com/kotemyaka-eng/vodka-overlay-prototype/blob/v0.8.1/COMPARISON.md).

## Method

The [native fixture](examples/nativeview/main.rs) passes sample values to the unmodified VODKA [overlay renderer](https://github.com/skuza-oss/vodka/tree/v0.8.1/crates/larp-overlay) and [scaling code](https://github.com/skuza-oss/vodka/blob/v0.8.1/crates/larp-gpu/src/overlay/fit.rs). Theme, active tab, displayed values and scroll position can affect a particular view. The patch renders come from [PanelCheck](ui/PanelCheck.cs) and [PerfCheck](ui/PerfCheck.cs). Each area is the width multiplied by the height of the bounding rectangle, including translucent areas. [Comparison layout](previews/comparison.html).

The VODKA team is welcome to reuse or adapt the community code and layouts under the project license, including individual features in the native renderer. The patch remains independent of upstream.
