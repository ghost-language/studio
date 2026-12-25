# Shader

A GPU program that computes the color of each pixel, for effects such as lighting, water, outlines or hit flashes.

```ghost
import canvas, { Shader } from "lumen:canvas";

let gray = new Shader("gray.wgsl");

function draw() {
    gray.send("amount", 0.5);
    canvas.setShader(gray);
    // Everything drawn here uses the shader.
    canvas.setShader();
}
```

Import it from `lumen:canvas`. Shaders are written in [WGSL](https://www.w3.org/TR/WGSL/) and define a `paint`
function:

```wgsl
struct Numbers { amount: f32 }

fn paint(pixel: Pixel) -> vec4f {
    let color = texel(pixel.uv) * pixel.color;
    let gray = dot(color.rgb, vec3f(0.3, 0.6, 0.1));
    return vec4f(mix(color.rgb, vec3f(gray), numbers.amount), color.a);
}
```

| Name | Description |
| --- | --- |
| `pixel.position` | The position of the pixel in the window or target |
| `pixel.uv` | The position in the image, from 0 to 1 |
| `pixel.color` | The drawing color, with components from 0 to 1 |
| `texel(uv)` | The color of the image at a position |
| `texture_size()` | The size of the image, in pixels |
| `time()` | The time since the game started, in seconds |
| `numbers` | The values set with `send()`, declared in `struct Numbers` |

To apply a shader to the whole screen, draw the game to a `Target` first, then draw the target with the shader.

### `new Shader(path: string)`

Loads a shader from the game's folder. Errors in the shader are reported with their line, like errors in Ghost code.

### `send(name: string, value: number | list | Color)`

Sets one of the shader's `Numbers`: a number, a list of numbers for a vector or matrix, or a color.
