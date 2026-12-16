# San Vanelona after dark

## What the fork has

The clock can follow the PC, hold an hour or advance on a time scale. The city renderer uses a moving key light, a procedural sun and opposite moon, stars, twilight colours and a final exposure adjustment. The clear daytime sky retains the retail texture. Sunrise and sunset are fixed at 06:00 and 18:00. The light takes a simplified arc, so this does not simulate latitude, calendar date, lunar phase or a different moonrise every day.

Rain draws moving cloud photographs in `gpu_renderer/rain.wgsl`. Snow uses direction-based noise in `gpu_renderer/snow.wgsl`. Both give an impression of depth. Neither samples a three-dimensional cloud volume between the camera and the sun. A storm can obscure the clear sky independently of the drawn disc.

The first night-light pass uses emissive surfaces, a material mask for windows, and a shared budget of eight local lights selected from cars, guards and glare markers. The light cones shade supported world materials. They can pass through walls, and the guard beam follows the actor's facing without a handheld prop. The city still has baked daytime illumination. The clock does not yet schedule traffic, pedestrians, activities or ambient sounds.

## What other games do

| Game and technical reference | System | Where it would matter in Skate 2 Unlimited |
| --- | --- | --- |
| [Horizon Forbidden West and Burning Shores, Guerrilla](https://www.guerrilla-games.com/read/nubis-cubed) | Volumetric clouds with time-dependent illumination | A cloud can cover the sun from one side of the city, with a bright rim and a matching shadow moving across the plaza. |
| [Red Dead Redemption 2, Rockstar's SIGGRAPH talk](https://advances.realtimerendering.com/s2019/) | Cloud and fog rendering linked to ambient light from the sky | Keep blue skylight under overhangs, warm the sun-facing side of obstacles at sunset and let fog soften distant towers. |
| [Forza Horizon 5, Playground Games](https://forza.net/news/forza-horizon-5-road-to-mexico-june-update) | Region-specific storms that grow over time and skies matched to weather | Give the Waterfront a bank of fog while Downtown stays clear. Make nearby pavement wet as the weather front crosses it. |
| [Assassin's Creed Shadows, Ubisoft](https://gdcvault.com/play/1035526/Rendering-Assassin-s-Creed-Shadows) | Dynamic weather, seasons and time of day with ray-traced indirect illumination | Let warm storefront light reach adjacent walls, pavement and the skater. Start with changing ambient probes so this can run on existing hardware. |
| [Assassin's Creed Origins, Ubisoft](https://news.ubisoft.com/en-us/article/1fBJdvSr4f7pMNH3EQ8Z2Y/assassins-creed-origins-building-living-worlds-through-artificial-intelligence) | NPC schedules driven by time | Shift pedestrian and traffic density by district, gather skaters at lit spots in the evening, and change patrol routes without changing career objectives. |
| [Ghost of Tsushima, Sucker Punch](https://blog.playstation.com/2021/01/12/how-stunning-visual-effects-bring-ghost-of-tsushima-to-life/) | Shared wind, time, terrain and wetness data for effects | Drive leaves, drifting mist, rain, snow and dust with the same wind that carries the clouds. |

## Suggested implementation order

1. **Share one sky state across materials.** Evaluate sun and moon directions, cloud cover, colour and exposure once per frame. Feed the same values to the sky, fog, shadow pass, character lighting, water and wet surfaces. Check the sun, its shadow and its reflection together at the Waterfront. Smooth the handover of shadow direction at dawn and dusk.
2. **Start with cloud shadows.** Advect a low-resolution weather map and project it onto the city along the sun direction. Fade to diffuse light as coverage increases. The shadow must stay in place while the camera rotates. Give snow and rain the same coverage map.
3. **Add optional volumetric clouds.** Sample a shallow 3D density field at reduced resolution. March a short distance toward the sun for self-shadowing, keep camera history and reject it after teleports. Preserve a lower-cost fallback. Check frame times at 21:9 and look for trails along rooftops and palm leaves.
4. **Make local lights believable.** Mark actual lamp fixtures and window materials, stagger lights at dusk and cull them in tiles. Attach a flashlight prop to the guard's hand and stop its beam against geometry. Test occlusion under bridges and headlights against walls.
5. **Give districts a daily rhythm.** Crossfade city ambience, change traffic and footfall at spawn time, and vary where skaters congregate. Keep explicit traffic settings and scripted career sequences authoritative.

These are proposals. No third-party game assets or additional imports are required for the current cycle.
