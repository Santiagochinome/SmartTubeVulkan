#version 450
precision mediump float;

layout(location = 0) in vec2 vLocal;
layout(location = 1) in vec4 vColor;
layout(location = 2) in vec2 vUv;
layout(location = 3) flat in vec2 vHalf;
layout(location = 4) flat in vec4 vParams;

layout(set = 0, binding = 0) uniform sampler2D atlas;
layout(set = 0, binding = 1) uniform sampler2DArray thumbs;

layout(location = 0) out vec4 outColor;

void main() {
    if (vParams.w > 0.5 && vParams.w < 1.5) {
        outColor = vec4(vColor.rgb, vColor.a * texture(atlas, vUv).r);
        return;
    }
    float r = vParams.x;
    if (vParams.w > 1.5) {
        vec3 rgb = texture(thumbs, vec3(vUv, vParams.y)).rgb * vColor.rgb;
        vec2 c = abs(vLocal) - vHalf + vec2(r);
        float e = length(max(c, 0.0)) + min(max(c.x, c.y), 0.0) - r;
        outColor = vec4(rgb, clamp(0.5 - e, 0.0, 1.0) * vColor.a);
        return;
    }
    // interior lejos de bordes y esquinas: no hace falta calcular la forma
    if (vParams.z == 0.0 && all(lessThan(abs(vLocal), vHalf - vec2(max(r, vParams.y) + 1.0)))) {
        // en un marco, el interior queda vacio
        outColor = vParams.y > 0.0 ? vec4(0.0) : vColor;
        return;
    }
    vec2 q = abs(vLocal) - vHalf + vec2(r);
    float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
    float soft = vParams.z;
    float a = soft > 0.0 ? 1.0 - smoothstep(-soft, soft, d) : clamp(0.5 - d, 0.0, 1.0);
    vec4 col = vColor;
    if (vParams.y > 0.0) {
        // solo el marco
        a *= clamp(d + vParams.y + 0.5, 0.0, 1.0);
    }
    outColor = vec4(col.rgb, col.a * a);
}
