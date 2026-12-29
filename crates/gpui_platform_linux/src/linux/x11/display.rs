use anyhow::Context as _;
use uuid::Uuid;
use x11rb::{
    connection::Connection as _, protocol::randr::ConnectionExt as _, xcb_ffi::XCBConnection,
};

use gpui::{Bounds, DisplayId, Pixels, PlatformDisplay, Size, point, px, size};
use gpui_util::ResultExt as _;

#[derive(Debug)]
pub(crate) struct X11Display {
    x_screen_index: usize,
    bounds: Bounds<Pixels>,
    monitors: Vec<Bounds<Pixels>>,
    uuid: Uuid,
}

impl X11Display {
    pub(crate) fn new(
        xcb: &XCBConnection,
        scale_factor: f32,
        x_screen_index: usize,
    ) -> anyhow::Result<Self> {
        let screen = xcb
            .setup()
            .roots
            .get(x_screen_index)
            .with_context(|| format!("No screen found with index {x_screen_index}"))?;
        // Requires RandR 1.5. Without it, the screen stands in for its monitors.
        let monitors = xcb
            .randr_get_monitors(screen.root, true)
            .context("requesting RandR monitors")
            .and_then(|cookie| cookie.reply().context("reading RandR monitors"))
            .log_err()
            .map(|reply| {
                reply
                    .monitors
                    .iter()
                    .map(|monitor| {
                        Bounds::new(
                            point(
                                px(monitor.x as f32 / scale_factor),
                                px(monitor.y as f32 / scale_factor),
                            ),
                            size(
                                px(monitor.width as f32 / scale_factor),
                                px(monitor.height as f32 / scale_factor),
                            ),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(Self {
            x_screen_index,
            bounds: Bounds {
                origin: Default::default(),
                size: Size {
                    width: px(screen.width_in_pixels as f32 / scale_factor),
                    height: px(screen.height_in_pixels as f32 / scale_factor),
                },
            },
            monitors,
            uuid: Uuid::from_bytes([0; 16]),
        })
    }
}

impl PlatformDisplay for X11Display {
    // An X screen spans every monitor, so it has no single refresh rate.
    fn refresh_interval(&self) -> Option<std::time::Duration> {
        None
    }

    fn id(&self) -> DisplayId {
        DisplayId::new(self.x_screen_index as u64)
    }

    fn uuid(&self) -> anyhow::Result<Uuid> {
        Ok(self.uuid)
    }

    fn bounds(&self) -> Bounds<Pixels> {
        self.bounds
    }

    fn monitor_bounds(&self) -> Vec<Bounds<Pixels>> {
        if self.monitors.is_empty() {
            vec![self.bounds]
        } else {
            self.monitors.clone()
        }
    }
}
