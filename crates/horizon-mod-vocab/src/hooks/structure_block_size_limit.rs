//! The `structure_block_size_limit` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Maximum `offset`/`size` limit for `SetStructureBlock` packet operations.
    /// The returned `limit` bounds only the `offset` and `size` fields of the
    /// `SetStructureBlock` packet; it starts as the vanilla limit (48) and a
    /// replace listener can override it. Server-side.
    ///
    /// Corner-based (`ScanArea`) structure size detection is NOT bounded by this
    /// hook.
    #[hook(
        side = "server",
        contract = "replace",
        out = "limit"
    )]
    fn structure_block_size_limit();
}
