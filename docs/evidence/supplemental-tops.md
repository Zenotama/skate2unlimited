# Additional female garment simulation

Unlimited visual extension to the clothing solver. The allowlist pairs model IDs with specific material instances. The selected meshes have readable cloth data. The draw path accepts their CPU pose only when available. Tailored garments can still need the ordinary skinned path. The supplemental displacement fades out at the waistband and is capped at 25 mm after rejecting the inward normal component.

A local original-data probe composed the selected recipes and loaded 16 level-zero bindings. Seven came from retail, six from the October beta wardrobe, and three from linked Skate 3 data. The retail sweatshirt emitted a simulated cloth draw in the native game. The focused constraint test checks waist pinning and the limits on movement. The linked track jacket retains its existing fallback for unmapped thin-body morph targets. These checks do not establish collision clearance for every body shape or garment pair.
