import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
// a: Uhr, Rausch 0 bis 1, Muedigkeit 0 bis 1, Knall 0 bis 1.  b: Seitenverhaeltnis, erstes Bild
struct P { a: vec4<f32>, b: vec4<f32>, }
@group(0) @binding(0) var bild: texture_2d<f32>;
@group(0) @binding(1) var frueher: texture_2d<f32>;
@group(0) @binding(2) var s: sampler;
@group(0) @binding(3) var<uniform> p: P;
fn misch(a: vec2<f32>) -> f32 { return fract(sin(dot(a, vec2(127.1, 311.7))) * 43758.5); }
fn dreh(c: vec3<f32>, w: f32) -> vec3<f32> { let k = vec3(0.57735); let co = cos(w); return max(c * co + cross(k, c) * sin(w) + k * dot(k, c) * (1.0 - co), vec3(0.0)); }
@fragment fn fragment(ein: FullscreenVertexOutput) -> @location(0) vec4<f32> {
  let uv = ein.uv; let t = p.a.x; let r = p.a.y; let m = p.a.z; let kn = p.a.w; let mi = uv - 0.5; let rad = length(mi * vec2(p.b.x, 1.0));
  // Wellen: lange Phase mit kleinen, in sich wiederholten Pulsen. Je staerker, desto dichter.
  let phase = 0.5 + 0.5 * sin(t * 0.55); let klein = 0.5 + 0.5 * sin(t * (3.0 + 4.0 * r)); let puls = clamp(phase * 0.65 + klein * klein * 0.35 + r * 0.25, 0.0, 1.0); let k = r * puls;
  var q = uv + vec2(sin(uv.y * 9.0 + t * 1.6), cos(uv.x * 7.0 + t * 1.3)) * (0.006 * r + 0.007 * m) * (0.4 + rad);
  q = 0.5 + (q - 0.5) * (1.0 - kn * 0.05 * rad);
  let cs = mi * (0.012 * k + 0.02 * kn);
  var c = vec3(textureSampleLevel(bild, s, q + cs, 0.0).r, textureSampleLevel(bild, s, q, 0.0).g, textureSampleLevel(bild, s, q - cs, 0.0).b);
  if kn > 0.02 { for (var i = 1; i < 5; i++) { c += textureSampleLevel(bild, s, 0.5 + (q - 0.5) * (1.0 - f32(i) * 0.018 * kn), 0.0).rgb; } c /= 5.0; }
  if m > 0.01 { // doppelt sehen und weich
    let d = vec2(sin(t * 0.7) * 0.022, cos(t * 0.5) * 0.008) * m; c = mix(c, textureSampleLevel(bild, s, q + d, 0.0).rgb, 0.45 * min(m * 2.0, 1.0));
    for (var i = 0; i < 6; i++) { let w = f32(i) * 1.047; c += textureSampleLevel(bild, s, q + vec2(cos(w), sin(w) * p.b.x) * 0.004 * m, 0.0).rgb * 0.5; } c /= 4.0;
  }
  if p.b.y < 0.5 {
    if r > 0.005 {
      // Echo: das letzte Bild, leicht vergroessert und gedreht, wieder hinein. Daraus entsteht der Tunnel.
      let w = 0.028 * k * sin(t * 0.8); let z = 1.0 - 0.034 * k * cos(t * 0.43); let e = mi * vec2(p.b.x, 1.0); var h = vec2(e.x * cos(w) - e.y * sin(w), e.x * sin(w) + e.y * cos(w)) / vec2(p.b.x, 1.0) * z + 0.5;
      // Verrutschte Bildbloecke wie bei kaputtem Video
      let takt = floor(t * (2.0 + 5.0 * r)); let gr = select(9.0, 22.0, misch(vec2(takt, 3.0)) > 0.5); let bl = floor(uv * vec2(gr * p.b.x, gr)); let z1 = misch(bl + takt * 1.7); var mosch = 0.0;
      if z1 < 0.34 * k { h += (vec2(misch(bl + takt), misch(bl * 1.3 + takt)) - 0.5) * 0.07; mosch = 0.3; }
      let alt = dreh(textureSampleLevel(frueher, s, h, 0.0).rgb, 0.05 + 0.10 * r); let staub = clamp((0.30 + 0.62 * k) * smoothstep(0.05, 0.45, rad + 0.35 * k) + mosch, 0.0, 0.93) * smoothstep(0.0, 0.12, r);
      c = mix(c, alt, staub);
    }
    if m > 0.01 { c = mix(c, textureSampleLevel(frueher, s, uv, 0.0).rgb, min(0.72, 0.9 * m)); }
  }
  if m > 0.01 { let g = dot(c, vec3(0.3, 0.6, 0.1)); c = mix(c, vec3(g) * vec3(0.86, 0.9, 1.06), 0.55 * m); c *= 1.0 - smoothstep(0.35, 1.0, rad) * 0.8 * m; let lid = abs(mi.y) * 2.0; c *= 1.0 - smoothstep(1.05 - 0.4 * m * (0.6 + 0.4 * sin(t * 0.9)), 1.15, lid) * step(0.4, m); }
  return vec4(c + kn * kn * vec3(0.16, 0.11, 0.05), 1.0);
}
