gpui: `WindowOptions` has a new `owner` field for a window that is secondary to
another one and shares entities with it. Code that lists every field of
`WindowOptions` must add `owner: None`.
