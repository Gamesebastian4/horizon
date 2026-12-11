//! The `item_stack_max_stack_size` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The maximum stack size for a specific item stack in a menu. Global client-side
    /// hook (`side = "client"`): it only affects client menus; server-side/LAN paths
    /// keep the vanilla limit unless the hook is extended to `both`.
    /// `stack` is the item stack being queried. `max_stack` arrives with
    /// the vanilla maximum (1-99). A listener may change `max_stack` to
    /// override the limit for this stack.
    #[hook(
        side = "client",
        contract = "listen",
        context = "loop",
        cancellable = false,
        target = "horizon_client_lib::menu::max_stack::native_item_stack_max_stack_size"
    )]
    fn item_stack_max_stack_size();
}
