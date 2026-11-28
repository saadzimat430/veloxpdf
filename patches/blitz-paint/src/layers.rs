use anyrender::PaintScene;
use kurbo::{Affine, Shape};
use peniko::Mix;

pub(crate) fn maybe_with_layer<S: PaintScene, F: FnOnce(&mut S)>(
    scene: &mut S,
    condition: bool,
    opacity: f32,
    transform: Affine,
    shape: &impl Shape,
    paint_layer: F,
) {
    if condition {
        scene.push_layer(Mix::Normal, opacity, transform, shape);
    }
    paint_layer(scene);
    if condition {
        scene.pop_layer();
    }
}
