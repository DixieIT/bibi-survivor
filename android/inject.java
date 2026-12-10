//% RESIZING_LAYOUT_ON_APPLY_WINDOW_INSETS
// Draw edge to edge. miniquad pads the view by the system bars, which left a black
// strip under the game where the gesture bar is; the game keeps its HUD and touch
// controls clear of the edges itself (touch::safe_inset).
v.setPadding(0, 0, 0, 0);
if (true) return insets;
//% END
