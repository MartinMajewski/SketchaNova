# Contract: SVG file

**Changed by specification 019**: the [profile contract](../../019-sketch-profiles/contracts/svg-profile.md) defines the shape of a profile. Only a profile has a fill.

## Example

```xml
<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape"
     width="297mm" height="210mm" viewBox="0 0 297 210" stroke-linejoin="round">
  <g id="Flange-4" inkscape:groupmode="layer" inkscape:label="Flange">
    <g id="Holes-7" inkscape:groupmode="layer" inkscape:label="Holes">
      <circle cx="50" cy="40" r="10" fill="none" stroke="#1e2228" stroke-width="0.35"/>
    </g>
  </g>
</svg>
```

## Rules

| Topic | Rule |
|---|---|
| Unit | 1 SVG unit = 1 mm. Numbers have a maximum of 6 decimals. |
| Area "Page" | `viewBox="0 0 width height"` of the page; y in the file = page height − y |
| Area "Drawing" | The bounds of the exported elements with half of each line width, plus the margin. Elements that are hidden in the file count too. |
| Order | The drawing order of the page. A later element is in front. |
| Layer and group | `<g>` with `id`, `inkscape:groupmode="layer"` and `inkscape:label` = the name |
| `id` | The name, with `_` for each character that is not an ASCII letter, a digit, `-` or `_`, then `-` and the id number. If the first character is not a letter, the `id` starts with `_`. |
| Line | `<line>` |
| Circle, and arc of 360° | `<circle>` |
| Arc | `<path>` with one `A` command, or two if the sweep is more than 180° |
| Polygon | `<polygon>` with its exact corners |
| Line colour | `stroke="#rrggbb"`. If alpha is less than 255, add `stroke-opacity`. |
| Fill | Only for circles and polygons, as on the canvas. Without a fill: `fill="none"`. If alpha is less than 255, add `fill-opacity`. |
| Hairline | `stroke-width="0.01"` for all elements |
| Construction | `stroke-dasharray="2 1"` (mm) |
| Hidden layer, group or element | `display="none"` on that `<g>` or shape |

## Hostile values

- In a name, `&`, `<`, `>` and `"` are escaped. A character that XML 1.0 does not permit becomes U+FFFD.
- A line width that is not a number, or is less than 0.01 mm, becomes 0.01 mm.
- An element that `Sketch::resolve` cannot resolve is not in the file.

## Functions

```rust
pub fn has_geometry(page: &Page, options: &SvgOptions) -> bool;
/// `progress` gets the completed part, 0.0 to 1.0.
pub fn to_svg(page: &Page, options: &SvgOptions, progress: impl FnMut(f32)) -> String;
/// Writes atomically, as `save` does.
pub fn export_svg(path: &Path, page: &Page, options: &SvgOptions, progress: impl FnMut(f32))
    -> Result<(), FileError>;
```
