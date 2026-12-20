//! Access to the graphics card.

use std::fmt;

/// Which graphics card to use on machines with two.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Power {
    /// The one that saves energy. An interface rarely needs more.
    #[default]
    Low,
    /// The faster one.
    High,
}

/// Why no graphics card could be used.
#[derive(Clone, Debug)]
pub enum GpuError {
    /// There is none that fits.
    NoAdapter(String),
    /// It refused to work.
    NoDevice(String),
}

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAdapter(e) => write!(f, "no usable graphics adapter: {e}"),
            Self::NoDevice(e) => write!(f, "the graphics adapter gave no device: {e}"),
        }
    }
}

impl std::error::Error for GpuError {}

/// A graphics card that is ready to draw.
#[derive(Clone, Debug)]
pub struct Gpu {
    /// The card.
    pub adapter: wgpu::Adapter,
    /// Connection to it.
    pub device: wgpu::Device,
    /// Takes work for it.
    pub queue: wgpu::Queue,
}

impl Gpu {
    /// An instance with the native back ends, or those named in `WGPU_BACKEND`.
    pub fn instance() -> wgpu::Instance {
        let mut d = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
        if std::env::var_os("WGPU_BACKEND").is_none() {
            d.backends = wgpu::Backends::PRIMARY;
        }
        wgpu::Instance::new(d)
    }

    /// Opens a card that can show `surface`, when given.
    pub async fn open(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
        power: Power,
    ) -> Result<Self, GpuError> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: match power {
                    Power::Low => wgpu::PowerPreference::LowPower,
                    Power::High => wgpu::PowerPreference::HighPerformance,
                },
                compatible_surface: surface,
                ..Default::default()
            })
            .await
            .map_err(|e| GpuError::NoAdapter(e.to_string()))?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("alovira"),
                required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
                required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            })
            .await
            .map_err(|e| GpuError::NoDevice(e.to_string()))?;
        Ok(Self { adapter, device, queue })
    }
}

/// Reads an 8 bit RGBA or BGRA texture back, row by row without gaps. Waits for the card.
pub fn read_pixels(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
) -> Option<Vec<u8>> {
    let size = texture.size();
    let row = size.width * 4;
    let stride = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("alovira pixels"),
        size: u64::from(stride) * u64::from(size.height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: None,
            },
        },
        size,
    );
    queue.submit([encoder.finish()]);
    buffer.map_async(wgpu::MapMode::Read, .., |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
    let data = buffer.get_mapped_range(..).ok()?;
    let rows = data.chunks_exact(stride as usize);
    Some(rows.flat_map(|r| &r[..row as usize]).copied().collect())
}
