#version 450

layout(location = 0) in vec4 inRect;    // x, y, w, h en pixeles logicos (1920x1080)
layout(location = 1) in vec4 inTop;
layout(location = 2) in vec4 inBottom;
layout(location = 3) in vec4 inUv;      // u0, v0, u1, v1
layout(location = 4) in vec4 inParams;  // radio, borde, suavizado, tipo (0 forma, 1 glifo)

layout(location = 0) out vec2 vLocal;
layout(location = 1) out vec4 vColor;
layout(location = 2) out vec2 vUv;
layout(location = 3) flat out vec2 vHalf;
layout(location = 4) flat out vec4 vParams;

const vec2 CORNERS[6] = vec2[](
    vec2(0, 0), vec2(1, 0), vec2(1, 1),
    vec2(0, 0), vec2(1, 1), vec2(0, 1));

void main() {
    vec2 c = CORNERS[gl_VertexIndex];
    float soft = inParams.z;
    vec2 size = inRect.zw + vec2(soft * 2.0);
    vec2 pos = inRect.xy - vec2(soft) + c * size;
    vLocal = (c - 0.5) * size;
    vHalf = inRect.zw * 0.5;
    vColor = mix(inTop, inBottom, c.y);
    vUv = mix(inUv.xy, inUv.zw, c);
    vParams = inParams;
    gl_Position = vec4(pos / vec2(1920.0, 1080.0) * 2.0 - 1.0, 0.0, 1.0);
}
