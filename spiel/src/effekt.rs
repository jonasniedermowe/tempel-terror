//! Bildeffekte mit Gedaechtnis: Rausch, Muedigkeit, Druckwelle. Laeuft nur, wenn etwas davon aktiv ist.
use bevy::{asset::AssetServer, core_pipeline::{Core3d, Core3dSystems, FullscreenShader, tonemapping::tonemapping}, prelude::*, render::{RenderApp, extract_component::{ExtractComponent, ExtractComponentPlugin}, render_resource::{binding_types::{sampler, texture_2d, uniform_buffer_sized}, *}, renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery}, view::ViewTarget}};

/// a: Uhr, Rausch, Muedigkeit, Knall (je 0 bis 1)
#[derive(Component, Clone, Copy, Default, ExtractComponent)] #[extract_app(RenderApp)] pub struct Effekt { pub a: Vec4 }
pub struct EffektPlugin;
impl Plugin for EffektPlugin { fn build(&self, app: &mut App) { app.add_plugins(ExtractComponentPlugin::<Effekt>::default()); if let Some(r) = app.get_sub_app_mut(RenderApp) { r.add_systems(Core3d, zeichne.in_set(Core3dSystems::PostProcess).before(tonemapping)); } } }
struct Teile { layout: BindGroupLayoutDescriptor, linse: Sampler, rohr: CachedRenderPipelineId, puffer: Buffer, form: TextureFormat }
#[allow(clippy::too_many_arguments)]
fn zeichne(view: ViewQuery<(&ViewTarget, &Effekt)>, cache: Res<PipelineCache>, geraet: Res<RenderDevice>, schlange: Res<RenderQueue>, server: Res<AssetServer>, voll: Res<FullscreenShader>, mut teile: Local<Option<Teile>>, mut alt: Local<Option<(Texture, TextureView)>>, mut ctx: RenderContext) {
    let (ziel, e) = view.into_inner(); let form = ziel.main_texture_format();
    if teile.as_ref().is_none_or(|t| t.form != form) {
        let layout = BindGroupLayoutDescriptor::new("rausch", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (texture_2d(TextureSampleType::Float { filterable: true }), texture_2d(TextureSampleType::Float { filterable: true }), sampler(SamplerBindingType::Filtering), uniform_buffer_sized(false, BufferSize::new(32)))));
        let rohr = cache.queue_render_pipeline(RenderPipelineDescriptor { label: Some("rausch".into()), layout: vec![layout.clone()], vertex: voll.to_vertex_state(), fragment: Some(FragmentState { shader: server.load("embedded://tempelterror/rausch.wesl"), targets: vec![Some(ColorTargetState { format: form, blend: None, write_mask: ColorWrites::ALL })], ..default() }), ..default() });
        let linse = geraet.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() });
        let puffer = geraet.create_buffer(&BufferDescriptor { label: Some("rausch"), size: 32, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        *teile = Some(Teile { layout, linse, rohr, puffer, form }); *alt = None;
    }
    let t = teile.as_ref().unwrap(); if e.a.y + e.a.z + e.a.w < 0.01 { *alt = None; return }
    let Some(rohr) = cache.get_render_pipeline(t.rohr) else { return }; let gr = ziel.main_texture().size();
    let erst = alt.as_ref().is_none_or(|a| a.0.size() != gr);
    if erst { let x = geraet.create_texture(&TextureDescriptor { label: Some("rausch_frueher"), size: gr, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: form, usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, view_formats: &[] }); let v = x.create_view(&TextureViewDescriptor::default()); *alt = Some((x, v)) }
    let (bild, sicht) = alt.as_ref().unwrap(); let mut roh = [0u8; 32]; for (i, f) in [e.a.x, e.a.y, e.a.z, e.a.w, gr.width as f32 / gr.height as f32, erst as u8 as f32, 0.0, 0.0].into_iter().enumerate() { roh[i * 4..i * 4 + 4].copy_from_slice(&f.to_le_bytes()) } schlange.write_buffer(&t.puffer, 0, &roh);
    let p = ziel.post_process_write(); let gruppe = geraet.create_bind_group("rausch", &cache.get_bind_group_layout(&t.layout), &BindGroupEntries::sequential((p.source, sicht, &t.linse, t.puffer.as_entire_binding())));
    let enc = ctx.command_encoder();
    { let mut d = enc.begin_render_pass(&RenderPassDescriptor { label: Some("rausch"), color_attachments: &[Some(RenderPassColorAttachment { view: p.destination, depth_slice: None, resolve_target: None, ops: Operations::default() })], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None }); d.set_pipeline(rohr); d.set_bind_group(0, &gruppe, &[]); d.draw(0..3, 0..1); }
    enc.copy_texture_to_texture(p.destination_texture.as_image_copy(), bild.as_image_copy(), gr);
}
