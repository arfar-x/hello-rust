use hello::{
    engine::{Engine, Object},
    on_render_callback,
};

fn main() {
    let mut engine = Engine::new(18);

    engine.screen.add_obj(Object {
        x: 1,
        y: 1,
        dx: 3,
        dy: 3,
        shape: '━',
        direction: hello::engine::ObjectDirection::Right,
    });
    engine.screen.add_obj(Object {
        x: 1,
        y: 1,
        dx: 1,
        dy: 1,
        shape: 'O',
        direction: hello::engine::ObjectDirection::Right,
    });

    engine.screen.on_render = Option::Some(on_render_callback);

    engine.run();
}
