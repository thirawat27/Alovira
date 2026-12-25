//! Draws the items of a pass.

use super::Renderer;
use super::scene::Backdrop;
use crate::encode::Source;

/// Draws items one after the other and joins shapes that can be drawn together.
pub(super) struct Brush<'a, 'p> {
    renderer: &'a Renderer,
    pass: &'a mut wgpu::RenderPass<'p>,
    shape_binding: &'a wgpu::BindGroup,
    glass_binding: &'a wgpu::BindGroup,
    /// What the glass of this pass looks through to.
    pub backdrop: Option<&'a Backdrop>,
    /// Shapes that were not drawn yet, with their image.
    shapes: Option<(u32, u32, u64)>,
    /// Which pipeline is set.
    glass: bool,
    picture: Option<u64>,
    /// How many shapes were drawn.
    pub drawn: u32,
}

impl<'a, 'p> Brush<'a, 'p> {
    pub fn new(
        renderer: &'a Renderer,
        pass: &'a mut wgpu::RenderPass<'p>,
        (shape_binding, glass_binding): (&'a wgpu::BindGroup, &'a wgpu::BindGroup),
    ) -> Self {
        Self {
            renderer,
            pass,
            shape_binding,
            glass_binding,
            backdrop: None,
            shapes: None,
            glass: false,
            picture: None,
            drawn: 0,
        }
    }

    pub fn item(&mut self, source: Source) {
        match source {
            Source::Shapes { first, count, image } => {
                if image != 0 && self.renderer.pictures.get(image).is_none() {
                    return;
                }
                if let Some((_, end, old)) = &mut self.shapes
                    && *end == first
                    && (*old == image || image == 0 || *old == 0)
                {
                    *end += count;
                    *old = (*old).max(image);
                    return;
                }
                self.flush();
                self.shapes = Some((first, first + count, image));
            }
            Source::Glass(index) | Source::Coated(index) | Source::Solid(index) => {
                self.flush();
                let pipelines = &self.renderer.pipelines;
                let (pipeline, behind) = match source {
                    // Its shader is never asked for a backdrop, but something has to be there.
                    Source::Solid(_) => {
                        (&pipelines.solid, self.renderer.pictures.get(0).map(|p| &p.binding))
                    }
                    Source::Coated(_) => (&pipelines.coated, self.backdrop.map(|b| &b.binding)),
                    _ => (&pipelines.glass, self.backdrop.map(|b| &b.binding)),
                };
                let Some(behind) = behind else { return };
                self.pass.set_pipeline(pipeline);
                self.pass.set_bind_group(0, self.glass_binding, &[]);
                self.pass.set_bind_group(1, behind, &[]);
                self.pass.draw(0..4, index..index + 1);
                (self.glass, self.picture) = (true, None);
            }
        }
    }

    /// Draws the shapes that still wait for others.
    pub fn flush(&mut self) {
        let Some((start, end, image)) = self.shapes.take() else { return };
        if self.glass || self.picture.is_none() {
            self.pass.set_pipeline(&self.renderer.pipelines.shape);
            self.pass.set_bind_group(0, self.shape_binding, &[]);
            self.glass = false;
        }
        if self.picture != Some(image)
            && let Some(p) = self.renderer.pictures.get(image)
        {
            self.pass.set_bind_group(1, &p.binding, &[]);
            self.picture = Some(image);
        }
        self.pass.draw(0..4, start..end);
        self.drawn += end - start;
    }

    /// Fills the area with the color behind everything.
    pub fn wipe(&mut self) {
        let Some(white) = self.renderer.pictures.get(0) else { return };
        self.pass.set_pipeline(&self.renderer.pipelines.wipe);
        self.pass.set_bind_group(0, self.glass_binding, &[]);
        self.pass.set_bind_group(1, &white.binding, &[]);
        self.pass.draw(0..3, 0..1);
        self.picture = None;
    }
}
