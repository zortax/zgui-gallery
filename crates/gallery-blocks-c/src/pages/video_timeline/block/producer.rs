//! The viewer's producer: a thread with a `SurfaceHandle` that renders whatever picture the
//! editor last sent and presents it. It renders only when the picture or the surface changes,
//! so a paused viewer costs nothing; playing, it renders each frame the playhead reaches.

use std::sync::{Arc, mpsc};

use zgui::prelude::*;
use zgui::surface::{GpuShare, SurfaceConfig, SurfaceEvent, SurfaceIntrinsic, wgpu};

use super::program::Picture;
use super::raster;

enum Message {
    Surface(SurfaceEvent),
    Show(Picture),
    Quit,
}

/// The handle the `surface` element shows, and the way pictures reach the thread. Dropping it
/// ends the thread and waits for it, so no frame is written after the viewer has gone.
pub struct Producer {
    pub handle: SurfaceHandle,
    sender: mpsc::Sender<Message>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Producer {
    pub fn start() -> Self {
        let handle = SurfaceHandle::new(SurfaceConfig {
            premultiplied: true,
            intrinsic: SurfaceIntrinsic::ratio(16.0 / 9.0),
        });
        let (sender, receiver) = mpsc::channel();
        // The sink runs on the UI thread during the frame: it forwards and returns.
        let events = sender.clone();
        handle.set_events(move |event| {
            let _ = events.send(Message::Surface(event));
        });
        let presenter = handle.clone();
        let thread = std::thread::Builder::new()
            .name("viewer".to_owned())
            .spawn(move || run(&receiver, &presenter))
            .ok();
        Self {
            handle,
            sender,
            thread,
        }
    }

    pub fn show(&self, picture: Picture) {
        let _ = self.sender.send(Message::Show(picture));
    }
}

impl Drop for Producer {
    fn drop(&mut self) {
        let _ = self.sender.send(Message::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// What the thread knows of the surface.
struct Target {
    gpu: Option<GpuShare>,
    width: u32,
    height: u32,
    visible: bool,
}

fn run(receiver: &mpsc::Receiver<Message>, handle: &SurfaceHandle) {
    let mut target = Target {
        gpu: None,
        width: 0,
        height: 0,
        visible: true,
    };
    let mut picture = None;
    // Three textures in turn: the one on screen, the one queued, and the one being written.
    let mut ring: Vec<Arc<wgpu::Texture>> = Vec::new();
    let mut turn = 0;
    let mut texels = Vec::new();
    loop {
        let Ok(first) = receiver.recv() else {
            return;
        };
        // Everything that arrived while the last frame rendered: only the newest picture counts.
        for message in std::iter::once(first).chain(receiver.try_iter()) {
            match message {
                Message::Quit => return,
                Message::Show(next) => picture = Some(next),
                Message::Surface(event) => {
                    if target.apply(event) {
                        ring.clear();
                    }
                }
            }
        }
        let (Some(gpu), Some(picture)) = (&target.gpu, &picture) else {
            continue;
        };
        if !target.visible || target.width == 0 || target.height == 0 {
            continue;
        }
        let width = (target.width / picture.proxy).max(1);
        let height = (target.height / picture.proxy).max(1);
        if ring
            .first()
            .is_some_and(|t| (t.width(), t.height()) != (width, height))
        {
            ring.clear();
        }
        if ring.len() < 3 {
            ring.push(Arc::new(texture(gpu, width, height)));
        }
        let texture = Arc::clone(&ring[turn % ring.len()]);
        turn += 1;
        raster::render(picture, width, height, &mut texels);
        gpu.queue().write_texture(
            texture.as_image_copy(),
            &texels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            texture.size(),
        );
        handle.present(texture);
    }
}

impl Target {
    /// Takes in a surface event. Returns whether the textures made so far are gone.
    fn apply(&mut self, event: SurfaceEvent) -> bool {
        match event {
            SurfaceEvent::Attached { gpu, size, .. } => {
                self.gpu = Some(gpu);
                (self.width, self.height) = (size.width, size.height);
                true
            }
            SurfaceEvent::Resized { size, .. } => {
                (self.width, self.height) = (size.width, size.height);
                false
            }
            SurfaceEvent::Visible(visible) => {
                self.visible = visible;
                false
            }
            SurfaceEvent::DeviceLost { gpu } => {
                self.gpu = Some(gpu);
                true
            }
            SurfaceEvent::Detached => {
                self.gpu = None;
                true
            }
        }
    }
}

fn texture(gpu: &GpuShare, width: u32, height: u32) -> wgpu::Texture {
    gpu.device().create_texture(&wgpu::TextureDescriptor {
        label: Some("viewer.frame"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}
