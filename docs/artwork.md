# Game artwork

Match Seppong's pixel art. Use `assets/yachter.png` as a reference for crisp silhouettes, strong outlines, limited palettes and blocky shading. Describe the subject, orientation, scale, palette and gameplay purpose in an asset brief.

Export PNGs and use lowercase kebab-case filenames such as `speed-power-up.png`. Center the subject and keep only the transparent padding needed for placement and hitbox alignment. Use a solid background when the game needs one.

Review sprites at gameplay size in portrait and landscape. Use `assets/yachter-mobile.png` as a reference for contrast and simplified lettering. The mobile paddle also supplies the menu bottle, outline and upright Beer Fountain bottle. After changing it, check the cap crop in `src/draw/fountain.rs` and run the sprite bounds test.

Capture matching before and after frames with [Gameplay previews](preview.md). For new artwork or audio, attach the references to the approved plan using the [plan template](approved-plan-template.md).
