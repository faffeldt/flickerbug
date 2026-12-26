// The GPU version of runtime.rs. Same names with `f_` in front, because GLSL has some of them built in
// and leaves edge cases open that Rust defines.

const float TAU = 6.283185307179586;

// GPUs divide with a small error, which floor and fract would turn into a wrong whole number.
float f_divide(float a, float b) {
    float quotient = a / b;
    float whole = round(quotient);
    return whole * b == a ? whole : quotient;
}

float f_remainder(float a, float b) {
    float size = abs(b);
    float rest = abs(a) - size * floor(f_divide(abs(a), size));
    if (rest < 0.0) rest += size;
    if (rest >= size) rest -= size;
    return a < 0.0 ? -rest : rest;
}

float f_sin(float angle) { return sin(angle - TAU * floor(angle / TAU)); }
float f_cos(float angle) { return cos(angle - TAU * floor(angle / TAU)); }
float f_atan2(float y, float x) { return x == 0.0 && y == 0.0 ? 0.0 : atan(y, x); }
float f_sqrt(float value) { return sqrt(value); }
float f_hypot(float x, float y) { return length(vec2(x, y)); }
float f_exp(float value) { return exp(value); }
float f_abs(float value) { return abs(value); }
float f_floor(float value) { return floor(value); }
float f_fract(float value) { return value - floor(value); }
float f_min(float a, float b) { return min(a, b); }
float f_max(float a, float b) { return max(a, b); }
float f_clamp(float value, float low, float high) { return min(max(value, low), high); }
float f_lerp(float from, float to, float amount) { return from + (to - from) * amount; }

float f_pow(float base, float exponent) {
    if (exponent == 0.0) return 1.0;
    if (base == 0.0) return exponent > 0.0 ? 0.0 : uintBitsToFloat(0x7f800000u);
    if (base > 0.0) return pow(base, exponent);
    if (floor(exponent) != exponent) return uintBitsToFloat(0x7fc00000u);
    float size = pow(-base, exponent);
    return f_remainder(exponent, 2.0) == 0.0 ? size : -size;
}

float f_smoothstep(float from, float to, float value) {
    float amount = f_clamp(f_divide(value - from, to - from), 0.0, 1.0);
    return amount * amount * (3.0 - 2.0 * amount);
}

float f_random(float x, float y, float z) {
    uint hash = 0x9e3779b9u;
    vec3 values = vec3(x, y, z);
    for (int i = 0; i < 3; i++) {
        uint bits = values[i] == 0.0 ? 0u : floatBitsToUint(values[i]);
        hash = (hash ^ bits) * 0x85ebca6bu;
        hash ^= hash >> 13;
        hash *= 0xc2b2ae35u;
        hash ^= hash >> 16;
    }
    return float(hash >> 8) / 16777216.0;
}

float f_noise(float x, float y, float z) {
    vec3 low = floor(vec3(x, y, z));
    vec3 high = low + 1.0;
    vec3 along = vec3(x, y, z) - low;
    along = along * along * (3.0 - 2.0 * along);
    vec4 row = mix(
        vec4(
            f_random(low.x, low.y, low.z),
            f_random(low.x, high.y, low.z),
            f_random(low.x, low.y, high.z),
            f_random(low.x, high.y, high.z)
        ),
        vec4(
            f_random(high.x, low.y, low.z),
            f_random(high.x, high.y, low.z),
            f_random(high.x, low.y, high.z),
            f_random(high.x, high.y, high.z)
        ),
        along.x
    );
    vec2 plane = mix(row.xz, row.yw, along.y);
    return mix(plane.x, plane.y, along.z);
}

vec3 f_rgb(float r, float g, float b) { return vec3(r, g, b); }
vec3 f_mix(vec3 from, vec3 to, float amount) { return from + (to - from) * amount; }

vec3 f_hsv(float hue, float saturation, float value) {
    vec3 ramp = abs(fract(hue + vec3(0.0, 2.0 / 3.0, 1.0 / 3.0)) * 6.0 - 3.0) - 1.0;
    return value * mix(vec3(1.0), clamp(ramp, 0.0, 1.0), saturation);
}

// `area` is where the bitmap starts in the texture, its width and its height.
float f_bitmap(ivec3 area, float x, float y) {
    x = floor(x);
    y = floor(y);
    if (!(x >= 0.0 && y >= 0.0 && x < float(area.y) && y < float(area.z))) return 0.0;
    // 35 is #.
    int pixel = area.x + int(y) * area.y + int(x);
    return texelFetch(bitmaps, ivec2(pixel % ROW, pixel / ROW), 0).r == 35u ? 1.0 : 0.0;
}
