# World Interactions

This is a PC gameplay extension. The pedestrian graph and waypoint data establish how NPCs use the environment. Player controls, eligibility, pricing and peer presentation are Unlimited decisions.

## Playing

Under Mods → World Interactions, vending, its prompts and discarded can physics each have a switch. All four settings default to On independently of the HUD preset. Walk up to a machine on foot, face it, release any other controls and tap D-pad Up or the corresponding keyboard binding. A second press requires releasing Up first. Move away or press B to cancel. Career collects $2 once at pickup. Free Skate and Online Free Skate cost nothing. A drink changes no player stats.

## What the game supplies

- The pedestrian motion graph uses UseVendingMachine, VendInsert, VendSelect, WaitForVend and VendCollect. The prop plugin and spawn path handle VendHandProp, HandPropDrink and HandPropLitter on pedestrian entities. The player's presentation and board use a separate skeleton and ownership model.
- PropMan retains waypoint groups with a local GUID and points with a position and facing. Fourteen unique single-point vending groups were found in the base city's simulation streams. Register on chunk load, even when the NPC factory skips the group. Remove on chunk unload. The same class can work on additional maps that stream it. A mesh name alone cannot distinguish a front-facing accessible dispenser from scenery.
- The insert, select, collect and coffee drink clips have 75, 70, 98 and 63 frames. A whole-skeleton decode fails because the clips supply six parts and the pedestrian hierarchy expects ten. The first five cover 25 matching body indices. The sixth belongs to the prop. Keep skater proportions, the carrying arm and board, blend the body into the pose before twist correction, and correct grip and cup reach in the Sidekick renderer. The player's collision body remains under normal simulation during the short alignment blend.
- Collection uses the grip change at about 49% of the collect track. The sequence takes 575 simulation ticks, about 9.6 seconds at 60 Hz. Release is an authored timing choice with a short wrist motion. The pop can uses the mounted prop mesh and its diffuse texture. No standalone vending sound set was identified. Short synthesized effects play on the existing effects bus.

## Ownership and replication

Add a class mapping and terms in the registry, an action timeline, an offer in the session adapter and any dedicated presentation. The session owns the input edge and the transition to delivered. A renderer or received pose cannot charge money. The existing career subtract and autosave routines persist the change. Prioritize active UI, native waypoint locks and nearby pedestrians. Cancel on target, mode or control changes. One cosmetic empty can per skater can bounce and roll for up to four seconds. It never enters scoring or the replicated dynamic object pool.

Peers see the body through normal pose replication. An optional WI1 capability following FX1 and X2 permits a current machine, phase, hand and optional loose position in the shared effects snapshot. A bare, untinted tutorial stamp uses the doubled X2 suffix so old replay readers can still strip the tag. Reuse the old schema when an older effects reader is present. There is no login, base frame or server deployment change. Occupancy is advisory among supporting peers. Earlier claims win and near-simultaneous claims use player ID. An old client, a dropped announcement or a relay that strips extensions can leave only pose visibility.

## Verification boundaries

Run the world interaction, HUD, input, capability and snapshot tests. The two mounted tests require read-only game media and a disposable save location. Check monotonic ticks through pickup and release, finite normalized transforms, the can mesh and texture, locks, early exits, exact cash events, late join, duplicate frames and the unchanged legacy encoding.

In game, inspect side and front views at several rotated machines with different bodies and board hands. Check feet, reach, can contact, sound, an occupied machine, bail, pause, travel and repeated purchases across a save reload. Compare two current clients with a mixed room, including a join during pickup and departure during disposal. Automated checks alone do not establish visual quality, live server forwarding or coverage of decorative machines.
