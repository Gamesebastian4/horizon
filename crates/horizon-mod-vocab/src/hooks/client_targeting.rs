//! The `client_targeting` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The crosshair targets a hangable candidate entity: `kind` is `"painting"` or
    /// `"item_frame"` (glow item frames are reported as `item_frame`) and `id` its
    /// network id. Fired for every candidate *before* the ray is checked against
    /// the entity, so a listener can set `canceled` to `true` to skip it and let
    /// the look continue to the block behind.
    /// Client-side targeting filter: neoforge = "none (client-side targeting filter)".
    /// Client-side, fired from `Game::painting_hit` and `Game::frame_hit`.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "canceled"
    )]
    fn client_targeting();
}
