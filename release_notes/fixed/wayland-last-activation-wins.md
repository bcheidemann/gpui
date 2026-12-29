gpui_platform_linux: On Wayland, when several windows are activated at once,
only the last one is now raised, as on other platforms. Before, the compositor
could honour the first request and refuse the rest.
