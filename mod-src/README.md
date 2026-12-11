# SkyGlider Native

Native mod prototype for Horizon. It adds a custom Hang Glider item to the mod's Creative tab and uses the server-side `entity_move` hook to slow a player's fast descent while moving horizontally.

The item is based on the vanilla elytra item for its equipment components and has its own icon and localized name. The glide effect remains passive for now; it is not yet conditional on wearing or holding the item, and there is no crafting recipe. Client prediction and in-game feel still need testing. Native code is not sandboxed.
