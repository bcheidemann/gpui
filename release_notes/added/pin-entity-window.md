gpui: `App::pin_entity` keeps an entity in one window, even when other windows
read it, and moves the focus listeners and window observers it registered
through its `Context` to that window, so a view can move between windows
without being rebuilt.
