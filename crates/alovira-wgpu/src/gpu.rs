//! Access to the graphics card.

use std::fmt;

/// Which graphics card to use on machines with two.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Power {
    /// The one that the screen is connected to, so that no picture has to be copied from one
    /// card to the other. Where that cannot be told, the one that saves energy.
    #[default]
    Screen,
    /// The one that saves energy.
    Low,
    /// The faster one.
    High,
}

/// Make and model of a graphics card, as numbered by the PCI standard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub struct Card {
    pub vendor: u32,
    pub device: u32,
}

/// Why no graphics card could be used.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum GpuError {
    /// There is none that fits.
    NoAdapter(String),
    /// It cannot draw into the window.
    NoSurface(String),
    /// It refused to work.
    NoDevice(String),
}

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAdapter(e) => write!(f, "no usable graphics adapter: {e}"),
            Self::NoSurface(e) => write!(f, "no graphics adapter can draw into the window: {e}"),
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
    /// Where it was found. Surfaces for more windows have to come from here.
    pub instance: wgpu::Instance,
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

    /// An instance with only the back end that starts fastest. On Windows, asking DirectX for
    /// its cards takes longer than all the rest. Some machines have no card for it, and need
    /// [`Gpu::instance`].
    pub fn quick_instance() -> wgpu::Instance {
        if !cfg!(windows) || std::env::var_os("WGPU_BACKEND").is_some() {
            return Self::instance();
        }
        let mut d = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
        d.backends = wgpu::Backends::VULKAN;
        wgpu::Instance::new(d)
    }

    /// An instance whose surfaces can be see-through. On Windows that is DirectX, which puts
    /// the picture into the composition of the desktop.
    fn composing_instance() -> wgpu::Instance {
        let mut d = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
        d.backends = if cfg!(windows) { wgpu::Backends::DX12 } else { wgpu::Backends::PRIMARY };
        d.backend_options.dx12.presentation_system = wgpu::Dx12SwapchainKind::DxgiFromVisual;
        wgpu::Instance::new(d)
    }

    /// How a surface has to be configured to show what lies below it, if it can.
    pub fn see_through_mode(
        &self,
        surface: &wgpu::Surface<'_>,
    ) -> Option<wgpu::CompositeAlphaMode> {
        let modes = surface.get_capabilities(&self.adapter).alpha_modes;
        // The renderer multiplies colors with their opacity. Metal only offers the other way
        // by name, and does it like this as well.
        let wanted =
            [wgpu::CompositeAlphaMode::PreMultiplied, wgpu::CompositeAlphaMode::PostMultiplied];
        let usable = if cfg!(target_vendor = "apple") { &wanted[..] } else { &wanted[..1] };
        usable.iter().copied().find(|m| modes.contains(m))
    }

    /// Opens a card to draw without a window.
    pub async fn without_window(power: Power) -> Result<Self, GpuError> {
        match Self::open(&Self::quick_instance(), None, power).await {
            Err(_) if cfg!(windows) => Self::open(&Self::instance(), None, power).await,
            result => result,
        }
    }

    /// Opens a card to draw into a window. `quick` comes from [`Gpu::quick_instance`], and
    /// `card` is the one that the screen of the window is connected to, if that is known. With
    /// `see_through`, another back end is tried when this one cannot show what lies below.
    pub async fn for_window(
        quick: wgpu::Instance,
        window: impl Into<wgpu::SurfaceTarget<'static>> + Clone,
        power: Power,
        card: Option<Card>,
        see_through: bool,
    ) -> Result<(wgpu::Surface<'static>, Self), GpuError> {
        let open = async |instance: wgpu::Instance| {
            let surface = instance
                .create_surface(window.clone())
                .map_err(|e| GpuError::NoSurface(e.to_string()))?;
            let gpu = Self::for_surface(&instance, &surface, power, card).await?;
            Ok((surface, gpu))
        };
        let first = open(quick).await;
        if see_through
            && !first.as_ref().is_ok_and(|(s, gpu)| gpu.see_through_mode(s).is_some())
            && let Ok((surface, gpu)) = open(Self::composing_instance()).await
            && gpu.see_through_mode(&surface).is_some()
        {
            return Ok((surface, gpu));
        }
        match first {
            Err(_) if cfg!(windows) => open(Self::instance()).await,
            result => result,
        }
    }

    /// Opens a card to draw into a surface that exists. `card` is the one that the screen of its
    /// window is connected to, if that is known.
    pub async fn for_surface(
        instance: &wgpu::Instance,
        surface: &wgpu::Surface<'_>,
        power: Power,
        card: Option<Card>,
    ) -> Result<Self, GpuError> {
        let card = card.filter(|_| power == Power::Screen);
        Self::open_card(instance, Some(surface), power, card).await
    }

    /// Opens a card that can show `surface`, when given.
    pub async fn open(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
        power: Power,
    ) -> Result<Self, GpuError> {
        Self::open_card(instance, surface, power, None).await
    }

    async fn open_card(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
        power: Power,
        card: Option<Card>,
    ) -> Result<Self, GpuError> {
        if let Some(card) = card {
            let all = instance.enumerate_adapters(wgpu::Backends::all()).await;
            let wanted = all.into_iter().find(|a| {
                let info = a.get_info();
                (info.vendor, info.device) == (card.vendor, card.device)
                    && surface.is_none_or(|s| a.is_surface_supported(s))
            });
            // Any card that works is better than the right one that does not.
            if let Some(a) = wanted
                && let Ok(gpu) = Self::with_adapter(instance, a).await
            {
                return Ok(gpu);
            }
        }
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: match power {
                    Power::Screen | Power::Low => wgpu::PowerPreference::LowPower,
                    Power::High => wgpu::PowerPreference::HighPerformance,
                },
                compatible_surface: surface,
                ..Default::default()
            })
            .await
            .map_err(|e| GpuError::NoAdapter(e.to_string()))?;
        Self::with_adapter(instance, adapter).await
    }

    async fn with_adapter(
        instance: &wgpu::Instance,
        adapter: wgpu::Adapter,
    ) -> Result<Self, GpuError> {
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("alovira"),
                required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
                required_limits: needed(&adapter.limits()),
                // Memory comes in blocks, and what is left of them is lost. Ever larger ones would
                // leave more empty than a program of this kind uses.
                memory_hints: wgpu::MemoryHints::Manual {
                    suballocated_device_memory_block_size: 4 << 20..8 << 20,
                },
                ..Default::default()
            })
            .await
            .map_err(|e| GpuError::NoDevice(e.to_string()))?;
        Ok(Self { adapter, device, queue, instance: instance.clone() })
    }
}

/// What to ask a card with these limits for.
fn needed(card: &wgpu::Limits) -> wgpu::Limits {
    /// Older iPhones and the simulator of iOS have one less than usual, and refused to work. The
    /// shaders pass on a single one.
    const PASSED_ON: u32 = 15;
    let usual = wgpu::Limits::default();
    let passed_on = card.max_inter_stage_shader_variables;
    wgpu::Limits {
        max_inter_stage_shader_variables: passed_on
            .clamp(PASSED_ON, usual.max_inter_stage_shader_variables),
        ..usual.using_resolution(card.clone())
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
    // The largest textures do not fit into one buffer, so they are read strip by strip.
    let most = device.limits().max_buffer_size / u64::from(stride);
    let strip = u32::try_from(most).unwrap_or(u32::MAX).clamp(1, size.height);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("alovira pixels"),
        size: u64::from(stride) * u64::from(strip),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let layout = wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(stride),
        rows_per_image: None,
    };
    let mut pixels = Vec::with_capacity(row as usize * size.height as usize);
    for y in (0..size.height).step_by(strip as usize) {
        let height = strip.min(size.height - y);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                origin: wgpu::Origin3d { x: 0, y, z: 0 },
                ..texture.as_image_copy()
            },
            wgpu::TexelCopyBufferInfo { buffer: &buffer, layout },
            wgpu::Extent3d { height, ..size },
        );
        queue.submit([encoder.finish()]);
        buffer.map_async(wgpu::MapMode::Read, .., |_| {});
        device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
        let data = buffer.get_mapped_range(..).ok()?;
        for line in data.chunks_exact(stride as usize).take(height as usize) {
            pixels.extend_from_slice(&line[..row as usize]);
        }
        drop(data);
        buffer.unmap();
    }
    Some(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An iPhone before the 8 and the simulator have 15 instead of 16, and got no window.
    #[test]
    fn a_card_that_passes_on_fewer_variables_is_enough() {
        let usual = wgpu::Limits::default();
        let card = |n| wgpu::Limits { max_inter_stage_shader_variables: n, ..usual.clone() };
        assert!(!usual.check_limits(&card(15)));
        assert!(needed(&card(15)).check_limits(&card(15)));
        // Others get what they got before.
        for n in [16, 31] {
            assert_eq!(needed(&card(n)), usual.clone().using_resolution(card(n)));
        }
        // One that cannot do it is told so.
        assert!(!needed(&card(14)).check_limits(&card(14)));
    }
}
