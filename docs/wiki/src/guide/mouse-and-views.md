# Mouse cursor and fixed views

Not every game walks around. Seated and point-and-click games, where the
player sits at a desk, a control panel or a table and uses things by
clicking on them, need two things the first-person player does not give
you: a **visible mouse cursor** that points at objects, and **fixed views**
the game switches between. Copperframe has both, and you can build a whole
seated scene without writing code.

## Fixed views (`psx.view`)

Add **Add component → Behaviours → Engine → Camera → psx.view** to an
empty entity and place it where the player's eyes should be, looking along
its −Z axis (the editor's forward). While a view is active:

- the camera sits at the entity and looks where it looks;
- a `psx.player` in the scene, if there is one, stands still;
- with **free_cursor** on (the default), the mouse cursor is shown and a
  click uses whatever it points at. With it off, the mouse looks around
  and a crosshair aims, like the first-person player.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `active` | on | The active view when the scene starts. Turn it off on all views but one |
| `free_cursor` | on | Show the cursor and click on things; off = mouse look with a crosshair |
| `look_yaw` | 0 | How far the view may turn left and right, in degrees. With a free cursor the view turns towards the cursor as it nears the screen edges; with mouse look, the mouse turns it up to this limit |
| `look_pitch` | 0 | The same for looking up and down |
| `fov` | 60 | Vertical field of view in degrees |
| `reach` | 10 | How far away things can be used, in metres |
| `action` | empty | An input action that switches to this view, for example `view_map`. Add the action on the **Input** page of Project Settings first |

A small `look_yaw` (10 to 20 degrees) with a free cursor gives the
"leaning towards what you look at" feel of seated games while keeping
the cursor easy to aim.

Views switch when one receives the message `activate`, from a
`psx.interactable`, a script, or its `action`. The message `deactivate`
returns control to the player.

## Clickable things (`psx.interactable`)

Add **Engine → Interaction → psx.interactable** to anything the player
should be able to use, and give it a **collider** (the cursor and the aim
ray hit colliders, not meshes). Pointing at it shows its prompt beside
the cursor and turns the cursor into a hand; a left click (the `interact`
action, which is also `E`) uses it.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `prompt` | Use | Shown while pointing or aiming at it |
| `text` | empty | Shown on screen when it is used |
| `text_seconds` | 3 | How long that text stays |
| `target` | empty | An entity that receives `message` when it is used |
| `message` | activate | The message sent to `target`. `activate` switches to a `psx.view` |
| `event` | empty | A game event logged when it is used, for [headless tests](testing.md) |
| `once` | off | It can be used only once (its prompt then disappears) |

`psx.interactable` also works with the walking player: aim at it and press
`E`.

## Example: a desk with a map

1. Create an entity **Desk view** at the chair, 1.2 m up, facing the desk.
   Add `psx.view` with `look_yaw` 15 and `look_pitch` 10.
2. Create an entity **Map view** above the map on the desk, rotated to look
   down at it. Add `psx.view` with `active` off.
3. Give the map a box collider and `psx.interactable` with prompt
   `Study the map`, `target` **Map view**.
4. Give a "back" button (or the edge of the map) a collider and
   `psx.interactable` with prompt `Back`, `target` **Desk view**.
5. Press **Play**. The cursor is free at the desk; click the map to look at
   it and click Back to return.

## From scripts

Lua and C# scripts can do the same and more:

| Lua | C# | Does |
| --- | --- | --- |
| `ctx:set_cursor_free(true)` | `ctx.SetCursorFree(true)` | Frees the cursor; `false` captures it for mouse look |
| `ctx:pointer()` | `ctx.Pointer()` | Cursor position over the view, x and y from -1 to 1 (y up), or nil |
| `ctx:pick(max)` | `ctx.Pick(max)` | The first collider under the cursor, interactive or not |
| `ctx:hovered()` | `ctx.Hovered()` | The usable entity under the cursor or aim |
| `ctx:set_active_view(e)` | `ctx.SetActiveView(e)` | Switches views (nil: back to the player) |

An entity with a script whose `self.prompt` is set (Lua) or whose
`Prompt` is set (C#) is usable with the cursor exactly as with the aim
ray; `on_interact` is called when it is clicked. Rust behaviours use the
same `interaction_prompt` and `on_interact`, plus `Ctx::set_cursor_free`,
`pointer`, `pointer_ray`, `pick`, `hovered` and `set_active_view` (see the
[Ctx reference](../reference/ctx.md#mouse-cursor-and-fixed-views)).

The cursor goes back to captured whenever a scene loads, so each scene
decides (a `psx.view` with `free_cursor` does it for you).

## Testing

Headless test scripts (version 2) can place the cursor with `pointer`:

```json
{"ticks": 1, "press": ["interact"], "pointer": [0.0, 0.0]}
```

See [Testing gameplay headless](testing.md).
