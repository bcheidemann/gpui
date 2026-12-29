gpui: `WindowOptions` has a new `owner` field, which asks the window manager on
Wayland and X11 to keep a window above its owner. Code that lists every field
of `WindowOptions` must add `owner: None`.
