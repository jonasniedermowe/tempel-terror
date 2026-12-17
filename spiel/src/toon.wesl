import bevy_pbr::render::{forward_io::{Vertex, VertexOutput, decompress_vertex}, mesh_functions, view_transformations::position_world_to_clip};
struct Param { licht: vec4<f32>, lampen: array<vec4<f32>, 4>, farben: array<vec4<f32>, 4>, weg: vec4<f32>, weg2: vec4<f32>, rand: vec4<f32>, misc: vec4<f32>, blitz: vec4<f32>, }
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> p: Param;

fn misch(a: vec2<f32>) -> f32 { return fract(sin(dot(a, vec2(127.1, 311.7))) * 43758.5); }
fn rausch(a: vec2<f32>) -> f32 { let i = floor(a); let f = fract(a); let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(misch(i), misch(i + vec2(1.0, 0.0)), u.x), mix(misch(i + vec2(0.0, 1.0)), misch(i + vec2(1.0, 1.0)), u.x), u.y); }
// Bodenfarbe nur aus dem Ort. Schatten benutzen dieselbe Funktion. misc.w: 0 Weg, 1 Fliesen, 2 Strasse
fn boden(q: vec2<f32>) -> vec3<f32> {
  let b = p.misc.z; let a = abs(q.y);
  if p.misc.w > 1.5 {
    if a > b - 2.2 { let k = abs(fract(q * vec2(0.5, 0.5) + vec2(0.0, 0.1)) - 0.5); var c = p.rand.rgb; if max(k.x, k.y) > 0.475 { c *= 0.86; } if a < b - 2.0 { c *= 0.72; } return c; }
    if a < 0.14 && fract(q.x / 5.0) < 0.5 { return vec3(0.92, 0.9, 0.8); }
    if abs(a - (b - 2.7)) < 0.07 { return vec3(0.92, 0.9, 0.8); }
    let z = q.x - 44.0 * floor(q.x / 44.0); if z < 4.0 && a < b - 2.9 { if fract(q.y / 1.5) < 0.55 { return vec3(0.92, 0.9, 0.84); } }
    return select(p.weg.rgb, p.weg2.rgb, rausch(q * vec2(0.3, 0.7)) > 0.62);
  }
  if p.misc.w > 0.5 {
    if a > b + 0.4 { return p.rand.rgb; }
    let k = floor(q / 2.0); let s = (k.x + k.y) - 2.0 * floor((k.x + k.y) / 2.0); let f = abs(fract(q / 2.0) - 0.5);
    if max(f.x, f.y) > 0.485 { return p.weg.rgb * 0.8; }
    return select(p.weg.rgb, p.weg2.rgb, s > 0.5);
  }
  let kante = b - 0.6 + (rausch(q * 0.35) - 0.5) * 2.4;
  if a > kante + 0.28 { let g = rausch(q * 0.6 + 9.0); return p.rand.rgb * select(1.0, 1.13, g > 0.62); }
  if a > kante { return p.rand.rgb * 0.62; }
  let g = rausch(q * vec2(0.35, 0.8)); let kn = floor(q * 0.7); let mi = kn + 0.3 + 0.4 * vec2(misch(kn + 3.0), misch(kn + 7.0)); let stein = step(0.82, misch(kn)) * step(length((q * 0.7 - mi) * vec2(1.0, 1.4)), 0.06 + 0.08 * misch(kn + 1.0));
  return mix(select(p.weg.rgb, p.weg2.rgb, g > 0.58), p.weg2.rgb * 0.82, stein);
}
fn beleuchte(c: vec3<f32>, ort: vec3<f32>) -> vec3<f32> {
  var l = p.licht.rgb;
  if p.licht.a > 0.01 { for (var i = 0; i < 4; i++) { let d = distance(ort.xz, p.lampen[i].xz); let h = max(0.0, 1.0 - d / 10.0); l += p.farben[i].rgb * floor(h * 4.0 + 0.5) / 4.0 * p.lampen[i].w * p.licht.a; } }
  return c * min(l, vec3(1.06));
}
fn bunt(c: vec3<f32>, ort: vec3<f32>) -> vec3<f32> {
  if p.misc.y < 0.01 { return c; }
  let w = p.misc.y * 1.5 * sin(p.misc.x * 1.1 + ort.x * 0.16 + ort.z * 0.22); let k = vec3(0.57735); let co = cos(w);
  return max(c * co + cross(k, c) * sin(w) + k * dot(k, c) * (1.0 - co), vec3(0.0));
}
// Laufbewegung. Nummer des Gliedes steckt in der Deckkraft, Takt und Ausschlag in der Marke des Dings:
// Bits 0-5 Takt, 6-10 Ausschlag, 11-15 Arme heben, 16-31 Bodenhoehe fuer den Schatten
fn lauf(v: vec3<f32>, a: f32, marke: u32) -> vec3<f32> {
  if a < 0.5 || a > 0.97 { return v; }
  let g = i32(round((1.0 - a) / 0.06)); let t = f32(marke & 63u) / 64.0 * 6.2832; let aus = f32((marke >> 6u) & 31u) / 31.0; let heb = f32((marke >> 11u) & 31u) / 31.0;
  var w = 0.0; var h = 0.64;
  if g == 1 { w = sin(t) * 0.95 * aus; } else if g == 2 { w = -sin(t) * 0.95 * aus; }
  else { h = 1.2; let s = select(1.0, -1.0, g == 3); w = mix(s * sin(t) * 0.8 * aus + 0.45, 1.9, heb); }
  let q = v.xy - vec2(0.0, h); let c = cos(w); let s = sin(w); return vec3(q.x * c - q.y * s, q.x * s + q.y * c + h, v.z);
}

@vertex fn vertex(ein: Vertex) -> VertexOutput {
  var o: VertexOutput; let v = decompress_vertex(ein, ein.instance_index); let w = mesh_functions::get_world_from_local(ein.instance_index); let marke = mesh_functions::get_tag(ein.instance_index);
  var q = v.position; @if(VERTEX_COLORS) q = lauf(v.position, v.color.a, marke);
  o.world_position = mesh_functions::mesh_position_local_to_world(w, vec4<f32>(q, 1.0)); o.position = position_world_to_clip(o.world_position.xyz);
  o.world_normal = mesh_functions::mesh_normal_local_to_world(v.normal, ein.instance_index);
  @if(VERTEX_COLORS) o.color = v.color;
  return o;
}
@fragment fn fragment(m: VertexOutput) -> @location(0) vec4<f32> {
  var c = m.color.rgb; let n = m.world_normal; let ort = m.world_position.xyz;
  if p.blitz.a > 2.5 { // Wasser, Wolken oder Sojasosse unter den Gruben
    let a = rausch(ort.xz * vec2(0.22, 0.5) + vec2(p.misc.x * 0.5, 0.0)); let b = rausch(ort.xz * vec2(0.3, 0.6) - vec2(p.misc.x * 0.35, 3.0)); c = p.blitz.rgb * select(select(0.8, 1.0, a + b > 0.85), 1.35, a + b > 1.32); c = beleuchte(c, ort);
  }
  else if p.blitz.a > 1.5 {
    if m.color.a < 0.5 { c = vec3(0.05, 0.035, 0.08); }
    else if n.y > 0.5 { c = boden(ort.xz) * (1.0 + clamp(ort.y, 0.0, 4.0) * 0.035); }
    else { let tief = m.color.r; c = p.weg2.rgb * select(0.62, 0.5, abs(n.x) > 0.5); if tief < 0.34 + 0.12 * rausch(ort.xz * 1.6 + ort.y) { c = p.rand.rgb * 0.86; } else { let z = floor(ort.y * 1.6); let f = abs(fract((ort.x + ort.z) * 0.6 + 0.5 * (z - 2.0 * floor(z / 2.0))) - 0.5); if f > 0.47 || fract(ort.y * 1.6) < 0.08 { c *= 0.84; } } c = mix(c, c * 0.35, clamp(-ort.y / 5.0, 0.0, 1.0)); }
    c = beleuchte(c, ort);
  }
  else if m.color.a < 0.5 { c = c; }                       // leuchtet selbst
  else if dot(n, n) < 0.1 { c = c; }                       // Kontur
  else {
    let d = dot(normalize(n), vec3(0.46, 0.76, 0.46));
    var s = vec3(0.60, 0.53, 0.72); if d > 0.22 { s = vec3(1.0); } if d > 0.93 { s = vec3(1.12); }
    c = beleuchte(c * s, ort);
  }
  if p.blitz.a <= 1.5 && dot(n, n) > 0.1 { c = mix(c, p.blitz.rgb, p.blitz.a); }
  return vec4(bunt(c, ort), 1.0);
}
