//! The GL backend gives every sampled texture (and sampler) of a pipeline layout its own unit, from
//! one counter across all stages and groups. A layout whose stages each fit the per-stage limit but
//! whose total does not is refused at `create_pipeline_layout`, instead of indexing past the backend's
//! unit array when a bind group is set.

use wgpu_test::{
    fail, gpu_test, valid, FailureCase, GpuTestConfiguration, GpuTestInitializer, TestParameters,
};

pub fn all_tests(vec: &mut Vec<GpuTestInitializer>) {
    vec.extend([
        GL_TEXTURE_UNITS_ARE_COUNTED_ACROSS_STAGES,
        GL_SAMPLER_UNITS_ARE_COUNTED_ACROSS_STAGES,
    ]);
}

fn layout_entries(
    vertex: u32,
    fragment: u32,
    ty: impl Fn() -> wgpu::BindingType,
) -> Vec<wgpu::BindGroupLayoutEntry> {
    (0..vertex + fragment)
        .map(|binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: if binding < vertex {
                wgpu::ShaderStages::VERTEX
            } else {
                wgpu::ShaderStages::FRAGMENT
            },
            ty: ty(),
            count: None,
        })
        .collect()
}

fn texture() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn sampler() -> wgpu::BindingType {
    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
}

fn check(ctx: wgpu_test::TestingContext, ty: fn() -> wgpu::BindingType, limit: u32, kind: &str) {
    let device = &ctx.device;
    let half = limit / 2;
    let layout = |vertex: u32, fragment: u32| {
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &layout_entries(vertex, fragment, ty),
        });
        device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        })
    };
    // The control: exactly the limit, split across the stages, is valid.
    valid(device, || layout(half, limit - half));
    // One over the limit in total, each stage within it, is refused.
    fail(
        device,
        || layout(half + 1, limit - half),
        Some(&format!("too many {kind} bindings for the gl backend")),
    );
}

#[gpu_test]
static GL_TEXTURE_UNITS_ARE_COUNTED_ACROSS_STAGES: GpuTestConfiguration =
    GpuTestConfiguration::new()
        .parameters(
            TestParameters::default()
                .limits(wgpu::Limits::downlevel_webgl2_defaults())
                .skip(FailureCase::backend(
                    wgpu::Backends::all() - wgpu::Backends::GL,
                )),
        )
        .run_sync(|ctx| {
            let limit = ctx.device.limits().max_sampled_textures_per_shader_stage;
            check(ctx, texture, limit, "sampledtextures");
        });

#[gpu_test]
static GL_SAMPLER_UNITS_ARE_COUNTED_ACROSS_STAGES: GpuTestConfiguration =
    GpuTestConfiguration::new()
        .parameters(
            TestParameters::default()
                .limits(wgpu::Limits::downlevel_webgl2_defaults())
                .skip(FailureCase::backend(
                    wgpu::Backends::all() - wgpu::Backends::GL,
                )),
        )
        .run_sync(|ctx| {
            let limit = ctx.device.limits().max_samplers_per_shader_stage;
            check(ctx, sampler, limit, "samplers");
        });
