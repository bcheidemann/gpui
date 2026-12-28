gpui: `App::pin_entity` keeps an entity in one window, even when other windows
read it, and moves the focus listeners and window observers it registered
through its `Context` to that window, so a view can move between windows
without being rebuilt.
Drawing in a window with a `WindowOptions::owner` no longer takes entities
away from the window they are already in, and `Window::on_unhandled_action`
receives actions that nothing in the window handled.
`App::pin_entity_tree` pins an entity together with everything it created, and
`App::unpin_entity_tree` reverses it.
