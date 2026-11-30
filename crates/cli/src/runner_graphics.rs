// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared graphics adapters for hosted PE workers.

use std::error::Error;
use std::sync::Arc;

use xenora_loader::ServicesState;
use xenora_loader::graphics::{
    FenceOperation, GraphicsBackendId, GraphicsError, NativeFence, TextureFormat, TexturedDraw,
};
use xenora_metal::NativeCompute;
use xenora_metal::sampler::MetalSampler;
use xenora_metal::texture_pipeline::{MetalRgba8Texture, Rgba8MipLevel, Rgba8TextureDesc};
use xenora_shader::{Architecture, PIXEL_ENTRY_POINT, VERTEX_ENTRY_POINT, compile_graphics};
use xenora_texture::{Bc1Upload, Bc1UploadDesc, SamplerDesc};

#[derive(Clone, Copy)]
pub enum Backend {
    Reference,
    Metal,
}

impl Backend {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "reference" => Some(Self::Reference),
            "metal" => Some(Self::Metal),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Reference => "reference",
            Self::Metal => "metal",
        }
    }

    pub fn id(self) -> GraphicsBackendId {
        match self {
            Self::Reference => GraphicsBackendId::SoftwareReference,
            Self::Metal => GraphicsBackendId::MetalNative,
        }
    }
}

pub fn compile_rgba_shader() -> Result<String, Box<dyn Error>> {
    Ok(compile_graphics(
        Architecture::Gfx1030,
        include_bytes!("../../../fixtures/rdna2/x9-constant-vs.bin"),
        include_bytes!("../../../fixtures/rdna2/x9-constant-ps.bin"),
    )?
    .msl)
}

/// Pixel stage that interpolates parameter 0 and samples `tex0` through
/// `samp0`: the translated `image_sample_lz` pair used by guest texture
/// binding. The vertex stage is the repository's varying fixture.
const IMAGE_SAMPLE_LZ_PS: &[u8] = &[
    0x00, 0x00, 0x08, 0xc8, 0x01, 0x00, 0x09, 0xc8, 0x00, 0x01, 0x0c, 0xc8, 0x01, 0x01, 0x0d, 0xc8,
    0x08, 0x0f, 0x9c, 0xf0, 0x02, 0x04, 0x40, 0x00, 0x0f, 0x18, 0x00, 0xf8, 0x04, 0x05, 0x06, 0x07,
    0x00, 0x00, 0x81, 0xbf,
];

pub fn compile_sampled_shader() -> Result<String, Box<dyn Error>> {
    Ok(compile_graphics(
        Architecture::Gfx1030,
        include_bytes!("../../../fixtures/rdna2/x9-varying-vs.bin"),
        IMAGE_SAMPLE_LZ_PS,
    )?
    .msl)
}

pub fn install_metal(state: &ServicesState) -> Result<(), Box<dyn Error>> {
    let flat_msl = compile_rgba_shader()?;
    let sampled_msl = compile_sampled_shader()?;
    let gpu = Arc::new(NativeCompute::new()?);
    let mut graphics = state
        .graphics
        .lock()
        .map_err(|_| "the hosted graphics context is poisoned")?;
    let fence_gpu = Arc::clone(&gpu);
    graphics.set_native_fence_factory(move |initial| {
        let fence = fence_gpu.new_render_fence(initial).map_err(backend_error)?;
        let adapter: NativeFence = Box::new(move |operation| {
            match operation {
                FenceOperation::CompletedValue => fence.completed_value(),
                FenceOperation::Signal(value) => fence.signal(value),
                FenceOperation::QueueWait { value, timeout } => fence.queue_wait(value, timeout),
                FenceOperation::HostWait { value, timeout } => fence.host_wait(value, timeout),
            }
            .map_err(backend_error)
        });
        Ok(adapter)
    })?;
    let flat_gpu = Arc::clone(&gpu);
    graphics.set_metal_backend(move |vertices, (width, height), clear| {
        flat_gpu
            .render_rgba8(
                &flat_msl,
                [VERTEX_ENTRY_POINT, PIXEL_ENTRY_POINT],
                vertices,
                &[[0.0; 4]; 3],
                [width, height],
                clear,
            )
            .map_err(backend_error)
    });
    let sampled_gpu = Arc::clone(&gpu);
    graphics
        .set_metal_textured_backend(move |draw| render_sampled(&sampled_gpu, &sampled_msl, draw));
    Ok(())
}

/// Submit one guest textured draw through the production Metal device.
fn render_sampled(
    gpu: &NativeCompute,
    msl: &str,
    draw: &TexturedDraw<'_>,
) -> Result<Vec<u8>, GraphicsError> {
    let sampler =
        MetalSampler::new(gpu.device(), SamplerDesc::nearest_clamp()).map_err(backend_error)?;
    let entries = [VERTEX_ENTRY_POINT, PIXEL_ENTRY_POINT];
    let extent = [draw.viewport.0, draw.viewport.1];
    let width = draw.texture.width as usize;
    let height = draw.texture.height as usize;
    match draw.texture.format {
        TextureFormat::Rgba8Unorm => {
            let desc = Rgba8TextureDesc::new(width, height, 1).map_err(backend_error)?;
            let level = Rgba8MipLevel::new_packed(0, width, height, draw.texture.bytes);
            let texture =
                MetalRgba8Texture::upload(gpu.device(), desc, &[level]).map_err(backend_error)?;
            gpu.render_rgba8_sampled(
                msl,
                entries,
                &draw.positions,
                &draw.texcoords,
                extent,
                draw.clear_color,
                Some((&texture, &sampler)),
            )
            .map_err(backend_error)
        }
        TextureFormat::Bc1Unorm => {
            let row_pitch = width.div_ceil(4) * 8;
            let desc = Bc1UploadDesc {
                width,
                height,
                mips: 1,
                layers: 1,
                format: 1,
                usage: 1,
                row_pitch,
                slice_pitch: row_pitch * height.div_ceil(4),
            };
            let upload = Bc1Upload::new(draw.texture.bytes, desc)
                .map_err(|error| GraphicsError::BackendError(format!("BC1 upload: {error:?}")))?;
            gpu.render_rgba8_sampled_bc1(
                msl,
                entries,
                &draw.positions,
                &draw.texcoords,
                extent,
                draw.clear_color,
                &upload,
                &sampler,
            )
            .map_err(backend_error)
        }
    }
}

fn backend_error(error: impl std::fmt::Display) -> GraphicsError {
    GraphicsError::BackendError(error.to_string())
}

pub fn trace(state: &ServicesState) {
    let Ok(graphics) = state.graphics.lock() else {
        return;
    };
    let presentation = Arc::clone(&graphics.last_presentation);
    drop(graphics);
    let Ok(frame) = presentation.lock() else {
        return;
    };
    let backend = match frame.backend {
        Some(GraphicsBackendId::SoftwareReference) => Backend::Reference.name(),
        Some(GraphicsBackendId::MetalNative) => Backend::Metal.name(),
        None => "none",
    };
    eprintln!(
        "trace graphics backend={backend} frames={} last_draws={} width={} height={}",
        frame.frame_index, frame.draw_count, frame.width, frame.height,
    );
}
