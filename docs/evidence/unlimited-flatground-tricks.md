# Unlimited flatground tricks

## Reference behavior

The retail Xbox 360 Vault includes the No-Comply and its Trick Guide inputs. The guide shows the stance-specific push button followed by an ollie. The retail `data/joystick/skater.pat` defines separate Ollie, PopShuvit and InwardHeelflip gestures. Unlimited uses the recognized Flick-It events from those patterns. The fork's scoring catalog already had a frontside 180 no-comply ID, but the retail Vault did not include its scoring record.

The planted variants run through `OnBoard / Trick / PushTrick / NoComply`, including states 951 or 952 (planting), 621 (foot plant), 622 (lift), and 623 (left ground). They retain the original timed foot lock and Boneless physical state (602). The foot-plant animation, supported states, and physical update addresses are documented in [the original planting investigation](action5-motion318-397-plantingfoot-2026-09-27.md) and [the Boneless physics investigation](hippy-436-boneless-footplant-2026-09-26.md). The fork routes the new releases into that subtree because the authored anticipation exits select individual vanilla releases.

## Unlimited behavior

- **Frontside 180 No-Comply.** Tap the no-comply push and flick an ollie while holding the left stick frontside. That selects the half-turn, which the airborne heading calculation completes. The left-stick direction mirrors with the riding stance.
- **No-Comply Shuvit.** Tap the same push and substitute the normal Pop Shuvit flick. The solver receives a progressive 180-degree turn in the deck's local plane during the airborne portion.
- **Pressure Flip.** Hold L3 and use the inward-heel scoop. It uses the inward-heel body clip with a changed rotation target during the scoop.

The 0.16-second push window, shorter lead-in on the two planted releases, pressure modifier, deck curves and base scores (100, 125 and 150 points) are Unlimited choices. Stock scoring still applies the normal stunt multiplier, stance, repetition, stationary and landing rules. The guide entries use stock gesture diagrams and reference clips for the underlying gestures.

## Validation

The Windows release was run in Waterfront freeskate with Skate 2 physics, the 17 packs from the installed `custom` directory available, and a scratch copy of the save. Each test submitted controller samples through the live client, followed the stunt into the stock landing path, and kept simulating through tick 350. All three banked positive scores and remained out of the wipeout state after landing.

| Trick | Observed motion | Banked points in the test |
| --- | --- | ---: |
| Frontside 180 No-Comply | Plant, lift and one scored half-turn | 56 |
| No-Comply Shuvit | Plant, independent deck turn and stable reversed-deck catch | 25 |
| Pressure Flip | Inward-heel-based flip with a quicker scoop and flat catch | 30 |

The shuvit trace showed the deck near level by touchdown, with its facing steady through the catch. The normal inward heel used the same flick without L3 and did not register as a custom trick. A guide controller probe loaded the retail Vault, opened the new category, selected all three entries in both stances, and checked that their reference clips resolve.
