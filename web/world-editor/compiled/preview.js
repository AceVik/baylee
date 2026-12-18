import { binary, cbor, encodePacket } from "./cbor.js";
const limit = 8 * 1024 * 1024;
const header = 12, stride = 24;
const bfm1 = 0x42464d31, bfm2 = 0x42464d32, bfm3 = 0x42464d33;
const skinSide = 512;
const jointLimit = 48;
const littleEndian = new Uint8Array(new Uint16Array([1]).buffer)[0] === 1;
const rad = Math.PI / 180;
const clamp = (x, lo, hi) => Math.min(hi, Math.max(x, lo));
// Shared across all characters, edits and dialog openings. A missing
// optional texture must not prevent the original vertex paint from drawing.
let pigment;
async function fetchPigment() {
    try {
        const response = await fetch("/complexion.rgba", { signal: AbortSignal.timeout(6000) });
        const size = skinSide * skinSide * 4;
        if (!response.ok || Number(response.headers.get("Content-Length")) > size)
            throw Error();
        const pixels = new Uint8Array(await response.arrayBuffer());
        if (pixels.length !== size)
            throw Error();
        return pixels;
    }
    catch {
        console.warn("Hautstruktur nicht verfügbar. Die Vorschau verwendet nur die Grundfarben.");
        return undefined;
    }
}
// The BFM2 trailer describes disjoint runs of vertices. Decode them to a
// compact joint index once, keeping the resting mesh usable for BFM1 and
// software rendering. No triangles or skin weights are sent per frame.
function decodeRig(view, start, count) {
    const invalid = Error("Ungültige Modelldaten.");
    const offset = Math.ceil(start / 4) * 4;
    if (offset + 8 > view.byteLength)
        throw invalid;
    const joints = view.getUint16(offset, true), samples = view.getUint16(offset + 2, true);
    const period = view.getUint32(offset + 4, true);
    const matrices = offset + 8 + 4 * joints;
    if (!joints || joints > jointLimit || samples < 2 || samples > 240 ||
        period < 100 || period > 30000 || matrices + samples * joints * 64 !== view.byteLength)
        throw invalid;
    const joint = new Uint8Array(count);
    let first = 0;
    for (let i = 0; i < joints; i++) {
        const end = view.getUint32(offset + 8 + i * 4, true);
        if (end <= first || end > count)
            throw invalid;
        joint.fill(i, first, end);
        first = end;
    }
    if (first !== count)
        throw invalid;
    const frames = new Float32Array(view.buffer, matrices);
    for (let i = 0; i < frames.length; i++) {
        if (!littleEndian)
            frames[i] = view.getFloat32(matrices + i * 4, true);
        if (!Number.isFinite(frames[i]) || Math.abs(frames[i]) > 32)
            throw invalid;
    }
    return { joint, frames, pose: new Float32Array(16 * joints), period };
}
// Interpolate adjacent, closely spaced joint deltas into one reusable GPU
// palette. The same pose drives the lighting and shadow passes.
export function poseAt({ frames, pose, period }, milliseconds) {
    const t = milliseconds % period / period * (frames.length / pose.length);
    const fraction = t - Math.floor(t);
    const left = Math.floor(t) * pose.length, right = (left + pose.length) % frames.length;
    for (let i = 0; i < pose.length; i++)
        pose[i] = frames[left + i] * (1 - fraction) + frames[right + i] * fraction;
    return pose;
}
// BFM1–3 from avatar/preview.rs. Keep buffers as views on the same
// response, directly usable by WebGL. Validate before any GPU work.
export function decodeFigure(data) {
    const invalid = Error("Ungültige Modelldaten.");
    if (data.byteLength < header || data.byteLength > limit)
        throw invalid;
    const view = new DataView(data);
    const version = view.getUint32(0);
    if (version !== bfm1 && version !== bfm2 && version !== bfm3)
        throw invalid;
    const count = view.getUint32(4, true), size = view.getUint32(8, true);
    const offset = header + count * stride;
    const Index = count <= 65535 ? Uint16Array : Uint32Array;
    const end = offset + size * Index.BYTES_PER_ELEMENT;
    if (count < 3 || size < 3 || size % 3 || end > data.byteLength ||
        (version === bfm1 && end !== data.byteLength))
        throw invalid;
    const vertices = new Uint8Array(data, header, count * stride);
    const indices = new Index(data, offset, size);
    if (!littleEndian) {
        for (let i = header; i < offset; i += stride) {
            for (let k = i; k < i + 12; k += 4)
                view.setUint32(k, view.getUint32(k, true));
            for (let k = i + 12; k < i + stride; k += 2)
                view.setUint16(k, view.getUint16(k, true));
        }
        for (let i = 0; i < size; i++)
            indices[i] = Index === Uint16Array
                ? view.getUint16(offset + i * 2, true) : view.getUint32(offset + i * 4, true);
    }
    for (let i = 0; i < size; i++)
        if (indices[i] >= count)
            throw invalid;
    let floor = Infinity, top = -Infinity, r2 = 0;
    for (let i = header; i < offset; i += stride) {
        const x = view.getFloat32(i, littleEndian), y = view.getFloat32(i + 4, littleEndian);
        const z = view.getFloat32(i + 8, littleEndian);
        if (!Number.isFinite(x) || !Number.isFinite(y) || !Number.isFinite(z))
            throw invalid;
        floor = Math.min(floor, y);
        top = Math.max(top, y);
        r2 = Math.max(r2, x * x + z * z);
    }
    const height = top - floor, radius = Math.sqrt(r2);
    if (height < 0.001 || height > 12 || radius > 12 || Math.abs(floor) > 12)
        throw invalid;
    let trailer = Math.ceil(end / 4) * 4;
    let skin;
    if (version === bfm3) {
        if (trailer + 8 > data.byteLength)
            throw invalid;
        const first = view.getUint32(trailer, true), length = view.getUint32(trailer + 4, true);
        trailer += 8;
        if (first + length > count || (!length && first) || trailer + 4 * length > data.byteLength)
            throw invalid;
        if (length) {
            const uv = new Uint16Array(data, trailer, length * 2);
            if (!littleEndian)
                for (let i = 0; i < uv.length; i++)
                    uv[i] = view.getUint16(trailer + 2 * i, true);
            skin = { first, uv };
            trailer += 4 * length;
        }
    }
    const rig = version === bfm1 ? undefined : decodeRig(view, trailer, count);
    return { vertices, indices, floor, height, radius, rig, skin };
}
// The light stays on the camera's left as the turntable rotates. Its
// orthographic depth map shades the clothes and casts onto the same plane
// used for the brass inlay, even when the figure has asymmetric wings.
const light = `
const vec3 sun = vec3(-0.541, 0.717, 0.439);
uniform vec2 bounds; // floor level, stature
uniform float reach;
vec3 lightSpace(vec3 p) {
  vec3 right = normalize(cross(vec3(0,1,0), sun));
  p.y -= bounds.x + 0.5 * bounds.y;
  return vec3(dot(right,p), dot(cross(sun,right),p), -dot(sun,p)) / reach;
}
`;
const vertex = `#version 300 es
precision highp float;
layout(location=0) in vec3 position;
layout(location=1) in vec3 normal;
layout(location=2) in vec3 color;
layout(location=3) in uint joint;
layout(location=4) in vec2 complexion;
uniform mat4 bones[${jointLimit}];
uniform bool posed;
uniform vec2 turn;
uniform vec2 tilt;
uniform vec2 scale;
uniform float center;
uniform bool fromLight;
out vec3 world;
out vec3 surface;
out vec3 paint;
out vec2 skinUV;
${light}
vec3 rotateY(vec3 p) {
  return vec3(turn.x*p.x + turn.y*p.z, p.y, turn.x*p.z - turn.y*p.x);
}
void main() {
  vec3 p = position, n = normal;
  if (posed) {
    mat4 skin = bones[joint];
    p = (skin * vec4(p,1)).xyz;
    // Cofactors preserve the normal under nonuniform scaling. The
    // determinant drops out when normalizing in the fragment shader.
    mat3 m = mat3(skin);
    n = mat3(cross(m[1],m[2]),cross(m[2],m[0]),cross(m[0],m[1])) * n;
  }
  world = rotateY(p);
  surface = rotateY(n);
  paint = color * 4.0;
  skinUV = complexion;
  vec2 yz = world.yz - vec2(center,0);
  float height = dot(yz, vec2(tilt.x, -tilt.y));
  float depth = dot(yz, tilt.yx);
  vec3 portrait = vec3(vec2(world.x, height) / scale, -depth / (reach * 2.0));
  gl_Position = vec4(fromLight ? lightSpace(world) : portrait, 1);
}
`;
const screen = `#version 300 es
out vec2 uv;
void main() {
  uv = vec2(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0);
  gl_Position = vec4(uv, 0, 1);
}
`;
const lighting = `#version 300 es
precision highp float;
uniform highp sampler2DShadow depthMap;
uniform vec2 tilt;
uniform vec3 rimLight;
out vec4 result;
${light}
float noise(vec2 p) {
  return fract(52.982 * fract(dot(p, vec2(0.06711056, 0.00583715))));
}
float visibility(vec3 p, float radius) {
  vec3 s = lightSpace(p) * 0.5 + 0.5;
  if (max(abs(s.x-0.5), abs(s.y-0.5)) > 0.49 || s.z >= 1.0) return 1.0;
  float sum = 0.0;
  vec2 texel = radius / vec2(textureSize(depthMap, 0));
  // Four bilinear depth comparisons soften seams without filtering colour.
  sum += texture(depthMap, s + vec3(vec2( 0.3, 0.9) * texel, 0));
  sum += texture(depthMap, s + vec3(vec2(-0.9, 0.3) * texel, 0));
  sum += texture(depthMap, s + vec3(vec2( 0.9,-0.3) * texel, 0));
  sum += texture(depthMap, s + vec3(vec2(-0.3,-0.9) * texel, 0));
  return sum * 0.25;
}
`;
const portrait = lighting + `
in vec3 world;
in vec3 surface;
in vec3 paint;
in vec2 skinUV;
uniform sampler2D skinMap;
void main() {
  // The bind-pose coordinates follow the head through every gesture.
  // Filter in texture space, then retire detail at small portrait sizes.
  vec3 pigment = paint;
  float glossScale = 1.0;
  vec2 du = dFdx(skinUV), dv = dFdy(skinUV);
  if (skinUV.x > 0.0) {
    float footprint = float(textureSize(skinMap, 0).x) * max(length(du), length(dv));
    float detail = 1.0 - smoothstep(1.1, 3.4, footprint);
    vec4 skin = textureGrad(skinMap, skinUV, du, dv);
    pigment *= mix(vec3(1.0), skin.rgb * (255.0 / 221.0), detail);
    glossScale -= 0.78 * skin.a * detail;
  }
  vec3 view = vec3(0, tilt.y, tilt.x);
  vec3 n = normalize(surface + vec3(0,0,1e-6));
  if (dot(n,view) < 0.0) n = -n; // two-sided hems and vanes
  float lit = visibility(world + reach*(0.0026*n + 0.0012*sun), 0.9);
  vec3 sky = mix(vec3(0.31,0.225,0.205), vec3(0.52,0.66,0.83), n.y*0.5+0.5);
  vec3 key = vec3(1.51,1.28,1.00) * lit * max(dot(n,sun),0.0);
  vec3 fill = vec3(0.18,0.23,0.26) * max(dot(n,vec3(0.64,0.08,0.76)),0.0);
  float rim = max(dot(n, normalize(vec3(0.9,0.65,-0.48))), 0.0);
  float edge = pow(1.0 - clamp(dot(view,n),0.0,1.0), 2.8);
  float glint = pow(max(dot(n, normalize(view+sun)),0.0), 46.0);
  vec3 gloss = vec3(1.0,0.85,0.6) * glint * lit * (0.024 + 0.18 * pigment.r) * glossScale;
  vec3 back = rimLight * rim * rim;
  float contact = smoothstep(0.0, 0.09, (world.y-bounds.x)/bounds.y);
  vec3 linear = pigment * (sky*(0.73+0.27*lit) + key + fill + back) + gloss;
  linear += edge * (back*0.36 + vec3(0.23,0.16,0.08)*lit*max(-n.x,0.0));
  linear *= mix(0.56,1.0,contact);
  vec3 display = pow(max(linear/(1.0+0.43*linear), vec3(0)), vec3(1.0/2.2));
  result = vec4(display + (noise(gl_FragCoord.xy)-0.5)/255.0, 1);
}
`;
const studio = lighting + `
in vec2 uv;
uniform vec2 scale;
uniform float center;
uniform vec2 turn;
float stroke(float d, float width) {
  float fuzz = max(fwidth(d)*0.7, 0.0001);
  return 1.0 - smoothstep(max(0.0,width-fuzz), width+fuzz, abs(d));
}
void main() {
  vec2 q = uv * scale;
  vec2 halo = uv*vec2(0.84,0.72) - vec2(0.1,0.17);
  float haze = exp(-2.2*dot(halo,halo));
  vec3 bg = mix(vec3(0.028,0.058,0.078),rimLight*0.52,haze);
  vec2 amber = uv + vec2(0.54,-0.6);
  bg += vec3(0.125,0.079,0.025) * exp(-2.4*dot(amber,amber));
  // Inverse projection onto the floor. All distances below use stature units.
  float z = ((bounds.x-center)*tilt.x - q.y) / tilt.y;
  vec2 floorUV = vec2(q.x,z) / bounds.y;
  float r = length(floorUV);
  float angle = atan(floorUV.x, floorUV.y) - atan(turn.y, turn.x);
  float ticks = smoothstep(0.973,1.0,cos(angle*48.0));
  float cuts = smoothstep(0.986,1.0,cos(angle*8.0));
  float band = stroke(r-0.315,0.006);
  float gold = stroke(r-0.303,0.0012) + stroke(r-0.326,0.0018)
             + band*(ticks*0.55 + cuts);
  vec3 ground = mix(vec3(0.045,0.081,0.10), vec3(0.22,0.29,0.28), exp(-7.0*r*r));
  ground += vec3(0.47,0.32,0.12) * min(1.0,gold) * smoothstep(0.0,0.18,tilt.y);
  float floorLight = visibility(vec3(q.x,bounds.x,z), 1.9);
  ground *= 1.0 - (1.0-floorLight)*0.46*exp(-3.1*r*r);
  ground *= 1.0 - 0.68*exp(-60.0*r*r);
  float fade = (1.0 - smoothstep(0.08,0.75,-floorUV.y)) * (1.0 - smoothstep(0.37,0.95,r));
  vec3 color = mix(bg, ground, fade);
  float feather = smoothstep(0.0,0.24,1.0-max(abs(uv.x),abs(uv.y)));
  result = vec4(color + (noise(gl_FragCoord.xy)-0.5)*0.016, mix(0.23*feather,1.0,fade));
}
`;
function shader(gl, vs, fs) {
    const program = gl.createProgram();
    try {
        for (const [kind, code] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) {
            const part = gl.createShader(kind);
            gl.shaderSource(part, code);
            gl.compileShader(part);
            gl.attachShader(program, part);
            gl.deleteShader(part);
        }
        gl.linkProgram(program);
        if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
            throw Error(gl.getProgramInfoLog(program) || "Shader");
        }
    }
    catch (e) {
        gl.deleteProgram(program);
        throw e;
    }
    return program;
}
function hardware(gl) {
    const resolution = 1024;
    const vertices = gl.createBuffer(), triangles = gl.createBuffer(), joints = gl.createBuffer();
    const coordinates = gl.createBuffer(), skinMap = gl.createTexture();
    let textured = false;
    const mesh = gl.createVertexArray();
    const shadow = gl.createTexture(), target = gl.createFramebuffer();
    const programs = [];
    function dispose() {
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.bindVertexArray(null);
        gl.useProgram(null);
        gl.deleteVertexArray(mesh);
        gl.deleteBuffer(vertices);
        gl.deleteBuffer(triangles);
        gl.deleteBuffer(joints);
        gl.deleteBuffer(coordinates);
        gl.deleteTexture(skinMap);
        gl.deleteFramebuffer(target);
        gl.deleteTexture(shadow);
        for (const program of programs)
            gl.deleteProgram(program);
    }
    try {
        programs.push(shader(gl, vertex, "#version 300 es\nvoid main() {}"));
        programs.push(shader(gl, screen, studio));
        programs.push(shader(gl, vertex, portrait));
        gl.bindVertexArray(mesh);
        gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, triangles);
        for (let i = 0; i < 3; i++)
            gl.enableVertexAttribArray(i);
        gl.vertexAttribPointer(0, 3, gl.FLOAT, false, stride, 0);
        gl.vertexAttribPointer(1, 3, gl.SHORT, true, stride, 12);
        gl.vertexAttribPointer(2, 3, gl.UNSIGNED_SHORT, true, stride, 18);
        gl.bindBuffer(gl.ARRAY_BUFFER, joints);
        gl.vertexAttribIPointer(3, 1, gl.UNSIGNED_BYTE, 1, 0);
        gl.enableVertexAttribArray(3);
        gl.bindBuffer(gl.ARRAY_BUFFER, coordinates);
        gl.vertexAttribPointer(4, 2, gl.UNSIGNED_SHORT, true, 4, 0);
        gl.useProgram(programs[2]);
        gl.uniform1i(gl.getUniformLocation(programs[2], "skinMap"), 1);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, skinMap);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([221, 221, 221, 0]));
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, shadow);
        gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, resolution, resolution);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
        gl.bindFramebuffer(gl.FRAMEBUFFER, target);
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, shadow, 0);
        gl.drawBuffers([gl.NONE]);
        gl.readBuffer(gl.NONE);
        if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE)
            throw Error("Tiefenpuffer");
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    }
    catch (e) {
        dispose();
        throw e;
    }
    const [depth, backdrop, model] = programs.map((program) => {
        const loc = (key) => gl.getUniformLocation(program, key);
        const positions = {
            turn: loc("turn"), tilt: loc("tilt"), scale: loc("scale"), center: loc("center"),
            reach: loc("reach"), bounds: loc("bounds"), fromLight: loc("fromLight"),
            bones: loc("bones[0]"), posed: loc("posed"), rim: loc("rimLight"),
        };
        return (figure, frame, fromLight = false) => {
            const { floor, height, radius } = figure;
            gl.useProgram(program);
            gl.uniform2f(positions.turn, Math.cos(frame.angle), Math.sin(frame.angle));
            gl.uniform2f(positions.tilt, Math.cos(frame.pitch), Math.sin(frame.pitch));
            gl.uniform2f(positions.scale, 0.5 * frame.span * gl.drawingBufferWidth / gl.drawingBufferHeight, 0.5 * frame.span);
            gl.uniform1f(positions.center, frame.center);
            gl.uniform1f(positions.reach, Math.hypot(radius, height * 0.5) * 1.05);
            gl.uniform2f(positions.bounds, floor, height);
            gl.uniform1i(positions.fromLight, Number(fromLight));
            gl.uniform3f(positions.rim, ...frame.rim);
            gl.uniform1i(positions.posed, Number(!!frame.pose));
            if (frame.pose && positions.bones)
                gl.uniformMatrix4fv(positions.bones, false, frame.pose);
        };
    });
    let shadowAngle = NaN;
    let shadowPosed = false;
    return {
        dispose,
        upload(figure, pixels) {
            gl.bindVertexArray(mesh);
            gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
            gl.bufferData(gl.ARRAY_BUFFER, figure.vertices, gl.STATIC_DRAW);
            gl.bindBuffer(gl.ARRAY_BUFFER, joints);
            gl.bufferData(gl.ARRAY_BUFFER, figure.rig?.joint ?? new Uint8Array(figure.vertices.length / stride), gl.STATIC_DRAW);
            if (pixels && !textured) {
                gl.activeTexture(gl.TEXTURE1);
                gl.bindTexture(gl.TEXTURE_2D, skinMap);
                gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, skinSide, skinSide, 0, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
                gl.generateMipmap(gl.TEXTURE_2D);
                gl.activeTexture(gl.TEXTURE0);
                textured = true;
            }
            if (figure.skin && textured) {
                gl.bindBuffer(gl.ARRAY_BUFFER, coordinates);
                // A new WebGL allocation is zero-filled, including the leading
                // and trailing plain vertices omitted from the wire representation.
                gl.bufferData(gl.ARRAY_BUFFER, figure.vertices.length / stride * 4, gl.STATIC_DRAW);
                gl.bufferSubData(gl.ARRAY_BUFFER, 4 * figure.skin.first, figure.skin.uv);
                gl.enableVertexAttribArray(4);
            }
            else {
                gl.disableVertexAttribArray(4);
                gl.vertexAttrib2f(4, 0, 0);
            }
            gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, figure.indices, gl.STATIC_DRAW);
            shadowAngle = NaN;
        },
        draw(figure, frame) {
            const indexType = figure.indices instanceof Uint16Array ? gl.UNSIGNED_SHORT : gl.UNSIGNED_INT;
            // Reframing a held pose does not move the figure or its shadow.
            if (frame.moving || !!frame.pose !== shadowPosed || frame.angle !== shadowAngle) {
                gl.bindTexture(gl.TEXTURE_2D, null);
                gl.bindFramebuffer(gl.FRAMEBUFFER, target);
                gl.viewport(0, 0, resolution, resolution);
                gl.clear(gl.DEPTH_BUFFER_BIT);
                gl.enable(gl.DEPTH_TEST);
                gl.enable(gl.POLYGON_OFFSET_FILL);
                gl.polygonOffset(1.25, 2);
                depth(figure, frame, true);
                gl.bindVertexArray(mesh);
                gl.drawElements(gl.TRIANGLES, figure.indices.length, indexType, 0);
                gl.disable(gl.POLYGON_OFFSET_FILL);
                gl.bindFramebuffer(gl.FRAMEBUFFER, null);
                gl.bindTexture(gl.TEXTURE_2D, shadow);
                shadowAngle = frame.moving ? NaN : frame.angle;
                shadowPosed = !!frame.pose;
            }
            gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);
            gl.clear(gl.DEPTH_BUFFER_BIT);
            gl.disable(gl.DEPTH_TEST);
            gl.bindVertexArray(null);
            backdrop(figure, frame);
            gl.drawArrays(gl.TRIANGLES, 0, 3);
            gl.enable(gl.DEPTH_TEST);
            model(figure, frame);
            gl.bindVertexArray(mesh);
            gl.drawElements(gl.TRIANGLES, figure.indices.length, indexType, 0);
        },
    };
}
// Some managed browsers disable WebGL. Rasterize the same indexed geometry
// at a bounded resolution there, with simple vertex lighting and a Z buffer.
function software(ctx) {
    return {
        upload() { },
        dispose() { },
        draw({ vertices, indices }, { angle, pitch, span, center, rim }) {
            const { width, height } = ctx.canvas;
            ctx.clearRect(0, 0, width, height);
            const bg = ctx.createRadialGradient(width / 2, height / 2, 0, width / 2, height / 2, height * 0.68);
            bg.addColorStop(0, "rgba(" + rim.map((v) => Math.round(v * 150)).join(",") + ",0.32)");
            bg.addColorStop(1, "#0b151a00");
            ctx.fillStyle = bg;
            ctx.fillRect(0, 0, width, height);
            const frame = ctx.getImageData(0, 0, width, height);
            const depth = new Float32Array(width * height).fill(-Infinity);
            const xy = new Float32Array(vertices.length / stride * 6);
            const c = Math.cos(angle), s = Math.sin(angle), u = Math.cos(pitch), v = Math.sin(pitch);
            const pixels = height / span;
            const packed = new DataView(vertices.buffer, vertices.byteOffset, vertices.byteLength);
            for (let i = 0, j = 0; i < vertices.length; i += stride, j += 6) {
                const x = packed.getFloat32(i, littleEndian), y = packed.getFloat32(i + 4, littleEndian) - center;
                const z = packed.getFloat32(i + 8, littleEndian);
                const front = z * c - x * s;
                xy[j] = width * 0.5 + pixels * (x * c + z * s);
                xy[j + 1] = height * 0.5 - pixels * (y * u - front * v);
                xy[j + 2] = y * v + front * u;
                const a = packed.getInt16(i + 12, littleEndian) / 32767;
                const ny = packed.getInt16(i + 14, littleEndian) / 32767;
                const b = packed.getInt16(i + 16, littleEndian) / 32767;
                const nx = a * c + b * s, nz = b * c - a * s;
                const light = 0.43 + 1.15 * Math.max(0, -nx * 0.54 + ny * 0.72 + nz * 0.44);
                for (let k = 0; k < 3; k++) {
                    const value = packed.getUint16(i + 18 + k * 2, littleEndian) * (4 / 65535) * light;
                    xy[j + 3 + k] = 255 * Math.pow(value / (1 + value * 0.43), 1 / 2.2);
                }
            }
            for (let i = 0; i < indices.length; i += 3) {
                const a = indices[i] * 6, b = indices[i + 1] * 6, d = indices[i + 2] * 6;
                const ax = xy[a], ay = xy[a + 1], bx = xy[b], by = xy[b + 1], dx = xy[d], dy = xy[d + 1];
                const area = (by - dy) * (ax - dx) + (dx - bx) * (ay - dy);
                if (Math.abs(area) < 1e-6)
                    continue;
                const x0 = Math.max(0, Math.ceil(Math.min(ax, bx, dx))), x1 = Math.min(width - 1, Math.max(ax, bx, dx));
                const y0 = Math.max(0, Math.ceil(Math.min(ay, by, dy))), y1 = Math.min(height - 1, Math.max(ay, by, dy));
                for (let y = y0; y <= y1; y++) {
                    for (let x = x0; x <= x1; x++) {
                        const wa = ((by - dy) * (x - dx) + (dx - bx) * (y - dy)) / area;
                        const wb = ((dy - ay) * (x - dx) + (ax - dx) * (y - dy)) / area;
                        const wd = 1 - wa - wb;
                        if (wa < 0 || wb < 0 || wd < 0)
                            continue;
                        const p = y * width + x, z = wa * xy[a + 2] + wb * xy[b + 2] + wd * xy[d + 2];
                        if (z <= depth[p])
                            continue;
                        depth[p] = z;
                        frame.data[p * 4 + 3] = 255;
                        for (let k = 0; k < 3; k++) {
                            frame.data[p * 4 + k] = wa * xy[a + 3 + k] + wb * xy[b + 3 + k] + wd * xy[d + 3 + k];
                        }
                    }
                }
            }
            ctx.putImageData(frame, 0, 0);
        },
    };
}
const neutral = [0.46, 0.73, 0.87];
// Rim tints in the order of the eight homeland paintings.
const sunlight = [
    [0.93, 0.79, 0.52], [0.36, 0.85, 0.57], [1.32, 0.49, 0.18], [1.04, 0.76, 0.43],
    [0.24, 0.91, 1.05], [1.12, 0.35, 0.52], [1.20, 0.57, 0.27], [0.67, 0.51, 1.24],
];
/** One instance per open wardrobe. Local turns, focus and zoom never send a request. */
export class Preview {
    canvas;
    report;
    events = new AbortController();
    observer;
    pointers = new Map();
    stage;
    restoring = false;
    fallback = false;
    figure;
    complexion;
    displayed = "";
    request;
    payload = "";
    timer = 0;
    frame = 0;
    animationTimer = 0;
    clipTime = 0;
    lastIdle;
    mode = "still";
    rim = neutral;
    hideHeadwear = false;
    angle = -15 * rad;
    pitch = 9 * rad;
    scale = 1;
    shift = 0;
    target = "full";
    tall = false;
    measuring = false;
    stature = 1;
    sampleTimer = 0;
    pendingSample;
    constructor(canvas, report) {
        this.canvas = canvas;
        this.report = report;
        const { signal } = this.events;
        this.observer = new ResizeObserver(() => this.draw());
        this.observer.observe(canvas);
        document.addEventListener("visibilitychange", () => {
            if (document.hidden)
                this.suspend();
            else
                this.draw();
        }, { signal });
        canvas.addEventListener("webglcontextlost", (event) => {
            event.preventDefault();
            this.suspend();
            this.restoring = true;
            this.stage = undefined;
            this.status("error", "3D-Ansicht wird wiederhergestellt …");
        }, { signal });
        canvas.addEventListener("webglcontextrestored", () => {
            this.restoring = false;
            this.setup();
            if (this.figure && this.stage) {
                this.stage.upload(this.figure, this.complexion);
                this.draw();
            }
        }, { signal });
        canvas.addEventListener("wheel", (event) => {
            event.preventDefault();
            const scale = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? canvas.clientHeight : 1;
            const cursor = 0.5 - (event.clientY - canvas.getBoundingClientRect().top) / canvas.clientHeight;
            this.zoom(Math.exp(clamp(-event.deltaY * scale * 0.0016, -0.5, 0.5)), cursor);
        }, { signal, passive: false });
        canvas.addEventListener("pointerdown", (e) => {
            if (e.button || this.pointers.size >= 2)
                return;
            canvas.setPointerCapture(e.pointerId);
            this.pointers.set(e.pointerId, e);
        }, { signal });
        canvas.addEventListener("pointermove", (e) => this.drag(e), { signal });
        canvas.addEventListener("lostpointercapture", (e) => this.pointers.delete(e.pointerId), { signal });
        this.setup();
    }
    setup() {
        try {
            const gl = this.canvas.getContext("webgl2", {
                antialias: true, alpha: true, premultipliedAlpha: false, preserveDrawingBuffer: true,
            });
            if (gl)
                this.stage = hardware(gl);
            else {
                const ctx = this.canvas.getContext("2d", { alpha: true, willReadFrequently: true });
                if (ctx) {
                    this.stage = software(ctx);
                    this.fallback = true;
                }
            }
        }
        catch (e) {
            console.warn("3D-Vorschau", e);
        }
        if (!this.stage)
            this.status("error", "Vorschau in diesem Browser nicht verfügbar.");
    }
    status(state, text = "") {
        if (this.canvas.dataset.preview === state && !text)
            return;
        this.canvas.dataset.preview = state;
        this.report(text, state === "ready" && !!this.figure?.rig);
    }
    lighting(tile) {
        const rim = sunlight[tile] ?? neutral;
        if (this.rim === rim)
            return;
        this.rim = rim;
        this.draw();
    }
    headwear(hidden) {
        this.hideHeadwear = hidden;
    }
    pose(mode) {
        if (this.mode === mode)
            return;
        this.mode = mode;
        this.suspend();
        this.draw();
    }
    sizing(enabled) {
        if (this.measuring === enabled)
            return;
        this.measuring = enabled;
        this.draw();
    }
    measure(npc, key, value) {
        if (key === "height") {
            // Uniform stature can be shown at display speed while dragging.
            // On release update() still requests the correctly sized Rust mesh.
            this.stature = 1 + value / 100;
            this.draw();
            return;
        }
        this.sample({ ...npc, appearance: { ...npc.appearance, [key]: value } });
    }
    // Sample the real skeleton at most ten times per second. All transient
    // drags share this queue. A committed update cancels any outstanding sample.
    sample(npc) {
        this.pendingSample = npc;
        if (!this.sampleTimer) {
            this.sampleTimer = window.setTimeout(() => {
                if (this.pendingSample)
                    this.update(this.pendingSample, true);
            }, 100);
        }
    }
    update({ role, appearance, equipped, costume }, sampling = false) {
        window.clearTimeout(this.sampleTimer);
        this.sampleTimer = 0;
        this.pendingSample = undefined;
        if (this.events.signal.aborted || (!this.stage && !this.restoring))
            return;
        this.stature = 1 + (appearance.height ?? 0) / 100;
        const body = JSON.stringify({
            role, appearance, equipped, costume: this.hideHeadwear ? { ...costume, head: "Bare" } : costume,
        });
        if (this.payload === body)
            return;
        this.payload = body;
        this.request?.abort();
        window.clearTimeout(this.timer);
        if (this.displayed === body) {
            this.draw();
            return;
        }
        const request = new AbortController();
        this.suspend();
        this.request = request;
        const tall = ["Angel", "Demon", "Hare", "Stag", "Drake"].includes(costume?.species ?? "");
        this.status("loading", this.figure ? "" : "Vorschau wird geladen …");
        this.timer = window.setTimeout(() => void this.load(body, tall, request.signal), this.figure && !sampling ? 80 : 0);
    }
    async load(body, tall, signal, retries = 2) {
        try {
            const response = await fetch("/api/figure", {
                method: "POST",
                headers: { "Content-Type": binary ? cbor : "application/json", "X-Baylee-Editor": "1" },
                body: binary ? encodePacket(JSON.parse(body)) : body,
                signal,
            });
            if (signal.aborted)
                return;
            // Aborting a previous fetch cannot interrupt a model already baking.
            if (response.status === 429 && retries > 0) {
                this.timer = window.setTimeout(() => void this.load(body, tall, signal, retries - 1), retries === 2 ? 150 : 400);
                return;
            }
            if (!response.ok || Number(response.headers.get("Content-Length")) > limit)
                throw Error("Vorschau nicht verfügbar.");
            const data = await response.arrayBuffer();
            if (signal.aborted)
                return;
            const figure = decodeFigure(data);
            if (figure.skin && !this.fallback) {
                this.complexion = await (pigment ??= fetchPigment());
                if (signal.aborted)
                    return;
            }
            this.figure = figure;
            this.tall = tall;
            this.stage?.upload(figure, this.complexion);
            this.displayed = body;
            this.draw();
        }
        catch {
            if (signal.aborted)
                return;
            this.payload = "";
            this.displayed = "";
            this.figure = undefined;
            this.canvas.width = 1;
            this.status("error", "Vorschau nicht verfügbar. Zum erneuten Laden eine Option ändern.");
        }
    }
    drag(e) {
        const last = this.pointers.get(e.pointerId);
        if (!last)
            return;
        this.pointers.set(e.pointerId, e);
        for (const [id, other] of this.pointers) {
            if (id === e.pointerId)
                continue;
            const distance = (p) => Math.hypot(p.clientX - other.clientX, p.clientY - other.clientY);
            this.zoom(distance(e) / Math.max(distance(last), 1));
            return;
        }
        const dy = (e.clientY - last.clientY) / this.canvas.clientHeight;
        this.angle += (e.clientX - last.clientX) * Math.PI * 1.7 / this.canvas.clientWidth;
        if (e.shiftKey)
            this.shift = clamp(this.shift + dy / this.scale, -0.9, 0.9);
        else
            this.pitch = clamp(this.pitch + dy * 1.4, 3 * rad, 36 * rad);
        this.draw();
    }
    rotate(degrees) {
        this.angle += degrees * rad;
        this.draw();
    }
    zoom(factor, anchor = 0) {
        const old = this.scale;
        this.scale = clamp(old * factor, 0.6, 3.2);
        this.shift = clamp(this.shift + anchor * (1 / old - 1 / this.scale), -0.9, 0.9);
        this.draw();
    }
    focus(target) {
        this.target = target;
        this.scale = 1;
        this.shift = 0;
        this.pitch = (target === "full" ? 9 : 5) * rad;
        this.draw();
    }
    reset() {
        this.angle = -15 * rad;
        this.focus("full");
    }
    suspend() {
        window.clearTimeout(this.animationTimer);
        cancelAnimationFrame(this.frame);
        this.frame = 0;
        this.lastIdle = undefined;
    }
    draw() {
        if (this.frame || !this.figure || !this.stage || document.hidden)
            return;
        window.clearTimeout(this.animationTimer);
        this.frame = requestAnimationFrame((time) => {
            this.frame = 0;
            const { canvas, figure, stage } = this;
            const w = canvas.clientWidth, h = canvas.clientHeight;
            if (!stage || !figure || w < 1 || h < 1 || document.hidden) {
                this.lastIdle = undefined;
                return;
            }
            const ratio = Math.min(devicePixelRatio, 2, (this.fallback ? 800 : 2048) / Math.max(w, h));
            if (canvas.width !== Math.round(w * ratio))
                canvas.width = Math.round(w * ratio);
            if (canvas.height !== Math.round(h * ratio))
                canvas.height = Math.round(h * ratio);
            const { floor, height, radius } = figure;
            // Use the radial envelope so a wing never clips halfway through a turn.
            let span = Math.max(1.18 * height, radius * 2.18 * h / w);
            let pivot = 0.49;
            if (this.target === "head") {
                // Keep room for the crown and hairpins while filling the stage
                // with the editable features. Winged silhouettes need more space.
                span = height * Math.max(this.tall ? 0.49 : 0.32, 0.27 * h / w);
                pivot = this.tall ? 0.80 : 0.863;
            }
            else if (this.target === "chest") {
                span = height * Math.max(0.7, 0.57 * h / w);
                pivot = this.tall ? 0.60 : 0.65;
            }
            else if (this.measuring) {
                // Full body uses a fixed floor and room for the tallest setting.
                // Auto-framing each height to fill the canvas would hide the edit.
                const room = 1.25 / this.stature;
                span *= room;
                pivot *= room;
            }
            const rig = this.fallback || this.mode === "still" ? undefined : figure.rig;
            const current = this.displayed === this.payload;
            const moving = !!rig && this.mode === "idle" && current;
            if (rig && moving) {
                // Freeze the clock while suspended. Bound the first step after a
                // blocked UI thread so a short pause never skips an entire gesture.
                const step = clamp(time - (this.lastIdle ?? time), 0, 100);
                this.clipTime = (this.clipTime + step) % rig.period;
                this.lastIdle = time;
            }
            const milliseconds = this.mode === "gesture" ? 3230 : this.clipTime;
            stage.draw(figure, {
                angle: this.angle, pitch: this.pitch, span: span / this.scale,
                center: floor + height * pivot + span * this.shift,
                rim: this.rim, pose: rig && poseAt(rig, milliseconds), moving,
            });
            if (current)
                this.status(this.fallback ? "fallback" : "ready");
            if (moving) {
                // Aim for 30 idle frames per second, including render work. Wake
                // just before vsync. Pointer input can always draw immediately.
                const delay = Math.max(0, time + 1000 / 30 - 2 - performance.now());
                this.animationTimer = window.setTimeout(() => this.draw(), delay);
            }
        });
    }
    dispose() {
        if (this.events.signal.aborted)
            return;
        this.events.abort();
        this.request?.abort();
        this.observer.disconnect();
        this.pointers.clear();
        this.suspend();
        window.clearTimeout(this.sampleTimer);
        window.clearTimeout(this.timer);
        this.stage?.dispose();
        this.stage = undefined;
        this.figure = undefined;
        const canvas = this.canvas;
        delete canvas.dataset.preview;
        // Drop GPU resources immediately. Keep only the last painted frame
        // through the native exit transition, without delaying dialog.close().
        const dialog = canvas.closest("dialog");
        const release = () => { canvas.width = canvas.height = 1; };
        const fading = dialog && !dialog.open ? dialog.getAnimations().find((animation) => "transitionProperty" in animation && animation.transitionProperty === "opacity") : undefined;
        if (fading) {
            const done = () => { if (!dialog?.open)
                release(); };
            void fading.finished.then(done, done);
        }
        else
            release();
    }
}
