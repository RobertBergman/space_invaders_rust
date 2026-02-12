# Space Invaders - Sprite & Character Reference

Reference material for authentic sprite rendering, sourced from
[ibbotson.co.uk character maps](https://www.ibbotson.co.uk/software/invaders/2020/12/22/space-invaders-charactermaps.html).

Reference images saved to project root:
- `ref_charactermap.jpg` — Full 16x16 character map (8x8 pixels per cell)
- `ref_shifted_invaders.jpg` — Invaders at all horizontal pixel offsets, both directions
- `ref_exploding_invaders.jpg` — Explosion sprites at offsets 0, 2, 4, 6

---

## Movement Stepping Table

All objects move on an 8-pixel vertical grid. Horizontal steps vary by object type.

| Object                     | Type      | Vertical Step | Horizontal Step |
|----------------------------|-----------|---------------|-----------------|
| Text                       | Character | 8             | 8               |
| Shield                     | Bitmap    | 8             | 2,5,7,8         |
| Saucer                     | Character | 8             | 2,4,6,8         |
| Saucer explosion           | Character | 8             | 2,4,6,8         |
| Player                     | Character | 8             | 1               |
| Player explosion 1         | Character | 8             | 1               |
| Player explosion 2         | Character | 8             | 1               |
| Invader explosion          | Character | 8             | 2,4,6,8         |
| Invader A1                 | Character | 8             | 4,8             |
| Invader A2                 | Character | 8             | 2,6             |
| Invader B1                 | Character | 8             | 4,8             |
| Invader B2                 | Character | 8             | 2,6             |
| Invader C1                 | Character | 8             | 4,8             |
| Invader C2                 | Character | 8             | 2,6             |
| Players Shot               | Sprite    | 4             | 1               |
| Players Shot explosion x3  | Sprite    | 1             | 1               |
| Invaders Shot              | Sprite    | 4,5           | 1               |
| Invaders Shot explosion x3 | Sprite    | 4,5           | 1               |

### Type meanings
- **Character**: Rendered from the 8x8 character map, aligned to character grid
- **Bitmap**: Pixel-level bitmap data (shields use destructible pixel grids)
- **Sprite**: Small objects rendered at arbitrary pixel positions

### Horizontal step explanation
The horizontal step values (e.g. "2,4,6,8") indicate the pixel offsets at which
pre-shifted versions of that sprite exist in the character map. For example, an
invader with steps "4,8" has versions shifted 0 and 4 pixels within its character
cells (repeating at 8 since that's one full cell width).

---

## Character Map Layout

The character map is a 16x16 grid (256 entries), each cell containing an 8x8 pixel
character. Characters are addressed in hex: row 3, column 0 = `0x30`.

### Notable positions
- `0x23` — Space character
- `0x26`, `0x28`, `0x2b`, `0x2c` — Borrowed from alien row for explosion logic
- `0x87`, `0x97`, `0xa7` — Small block of spaces used by explosion logic
- `0xf7` — Upside-down Y (⅄)

### Approximate row contents
| Row(s) | Content |
|--------|---------|
| 0x0_   | Mostly unused/control characters |
| 0x1_   | Small UI sprite elements |
| 0x2_   | Symbols, special characters |
| 0x3_   | Digits 0-9, punctuation |
| 0x4_   | Letters A-P (approximately) |
| 0x5_   | Letters Q-Z, additional symbols |
| 0x6_   | Shot sprites, small explosion parts |
| 0x7_   | Saucer halves, player ship parts |
| 0x8_   | Player parts, explosion parts |
| 0x9_   | Explosion and sprite parts |
| 0xA_–0xF_ | Invader sprites (all types, both frames, pre-shifted) |

---

## Invader Rendering Details

### Animation frames
Each invader type has two animation frames (e.g. A1/A2). The frame alternates
each time the invader grid takes a step.

### Frame-to-offset pairing
- **Frame 1** (A1, B1, C1): Uses horizontal offsets 4, 8 (i.e. 0 and 4-pixel shift)
- **Frame 2** (A2, B2, C2): Uses horizontal offsets 2, 6

This means as invaders march left-to-right, they cycle through offsets 0→2→4→6→8
and alternate between frame 1 and frame 2 at each step.

### Gap spacing
The gap between invaders varies depending on direction of travel:
- 2-pixel gap or 6-pixel gap, alternating with the shift offset.

### Last alien standing
When only one alien remains, it moves with **3-pixel right-to-left steps** instead
of the normal 2-pixel steps. Three spare bitmap characters are used, rotating the
image to match the drawing at each position.

---

## Hardware Notes (Original Arcade)

The original Space Invaders hardware had a **shift register** that allowed non-8-pixel
aligned vertical offsets. Although invaders always appear on 8-pixel vertical
boundaries, the hardware clears 8 pixels above each invader as a drawing side effect.

In a character-map implementation, this creates edge cases:
- Aliens at certain offsets have quarter-image pixels that overlap with neighbor
  character cells
- When a neighbor alien dies, those borrowed pixels must be corrected
- Explosion images at certain offsets must also borrow pixels from adjacent
  character cells (only one explosion appears at a time)

---

## Sprite Dimensions (Original Arcade)

All sprites are stored as 8-pixel-tall rows. Width varies by type:

| Sprite         | Width (px) | Height (px) | Notes                        |
|----------------|------------|-------------|------------------------------|
| Invader C      | 8          | 8           | "Squid" — top row, 30 pts   |
| Invader A      | 11         | 8           | "Crab" — middle rows, 20 pts|
| Invader B      | 12         | 8           | "Octopus" — bottom rows, 10 pts |
| Player         | 13         | 8           | Spans 2 character cells      |
| Saucer         | 16         | 8           | Spans 2 character cells      |
| Player bullet  | 1          | 4           | Single pixel wide            |
| Alien bullet   | 3          | 7           | 3 different animated styles  |
| Explosion      | 13         | 8           | Used for invader death        |

### Original display
- **Resolution**: 256×224 (physically rotated 90° in cabinet)
- **Visible area**: 224×256 as seen by player
- All coordinates snap to 8-pixel vertical grid
