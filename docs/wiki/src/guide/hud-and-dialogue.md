# HUD and dialogue

Gameplay can put its own text and pictures on the screen, such as a
battery meter, a depth gauge, a score or a map, and show conversations
in a dialogue box that types out line by line. The font of all of it is a
project setting, with a built-in pixel font for the authentic low-res
look.

## Talking things (`psx.dialogue`)

The no-code way: add **Add component → Behaviours → Engine → Interaction
→ psx.dialogue** to anything with a collider. Aiming at it (or pointing at
it with a [free cursor](mouse-and-views.md)) shows its prompt; using it
opens the dialogue box.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `prompt` | Talk | Shown while aiming or pointing at it |
| `speaker` | empty | The name on the plate above the box; empty = no plate |
| `lines` | `Hello.\|Goodbye.` | What is said. `\|` starts a new box |
| `event` | empty | A game event logged when the conversation starts |
| `once` | off | It can be talked to only once |

While the box shows, the player stands still and nothing else can be
used. The interact action (`E` or a left click) first finishes the line
that is typing, then shows the next one, then closes the box. A small
`v` in the corner means more follows; `x` means the last line.

## The HUD canvas

HUD positions use a canvas **240 units tall**, as wide as the game view's
shape (320 units at 4:3). The same layout therefore looks the same at any
window size and in PS1 or PS2 style, and at PS1 resolution one unit is one
pixel.

Each element has an **anchor**: `top_left`, `top`, `top_right`, `left`,
`center`, `right`, `bottom_left`, `bottom` or `bottom_right`. The anchor
names both the point of the screen the element is placed from and the
point of the element that sits there. The `x, y` offset moves it from
there (+x right, +y down):

| Anchor | Offset | Where it ends up |
| --- | --- | --- |
| `top_left` | `8, 8` | 8 units in from the top-left corner |
| `bottom_right` | `-8, -8` | 8 units in from the bottom-right corner |
| `center` | `0, 0` | Centred |
| `top` | `0, 12` | Centred, 12 units below the top edge |

Elements have an id; placing an element with an id that exists replaces
it, which is how you update a counter every tick. They stay until removed
or until the scene changes, and are drawn in id order (so `a_background`
comes before `b_text`).

### From Lua

```lua
return {
  fixed_update = function(self, ctx)
    local depth = ctx:get_state("depth") or 0
    ctx:hud_text("depth", "DEPTH " .. depth .. "m", -8, 8, 8, "#ffcc00", "top_right")
  end,
  on_interact = function(self, ctx, by)
    ctx:hud_image("map", "assets/ui/map.png", 0, 0, 160, 0, "center")
    ctx:say("That's the old mine.", "Caretaker")
    ctx:say("Nobody goes down there any more.", "Caretaker")
  end,
}
```

`ctx:hud_text(id, text, x, y, size, color, anchor)`: everything after
`text` is optional; `size` is the line height in units (8 by default),
`color` is `"#rgb"`, `"#rrggbb"` or `"#rrggbbaa"`. `\n` in the text starts a
new line.

`ctx:hud_image(id, path, x, y, width, height, anchor)`: `path` is a PNG or
JPEG in the project, such as `"assets/ui/map.png"`. A `width` or `height`
of 0 uses the image's own size, keeping its shape when only one is given.
Images are drawn with nearest filtering, so pixel art stays crisp.

`ctx:hud_remove(id)`, `ctx:hud_clear()`, `ctx:say(text, speaker)`,
`ctx:dialogue_active()` and `ctx:clear_dialogue()` do what they say.

C# has the same methods in PascalCase with named optional arguments
(`ctx.HudText("depth", text, x: -8, y: 8, anchor: "top_right")`), and
Rust uses `Ctx::set_hud` with `copperframe_game::hud::HudElement` (see the
[Ctx reference](../reference/ctx.md#hud-elements-and-dialogue)).

## Font and dialogue speed

**Project settings → Game UI**:

- **HUD font**: *Default* (the menus' font), *Pixel (built in)* (the
  engine's own crisp 5×7 font, best for the PS1 look), or a `.ttf` or
  `.otf` file you put in the assets folder (for example
  `assets/fonts/myfont.ttf`). A font file is used by the game's menus too.
  Many free pixel fonts come as TTF files; check their licence before you
  ship them.
- **Dialogue speed**: characters per second (40 by default); 0 shows each
  line at once.

These are stored in `project.json` as `ui {font, dialogue_speed}`.

## Testing

Each dialogue line logs a `dialogue` event (`speaker`, `text`) when it
appears, and `dialogue_finished` after the last one, so headless tests can
expect them. To get through a conversation in a test script, press
`interact` twice per line (once to finish typing, once to move on).
