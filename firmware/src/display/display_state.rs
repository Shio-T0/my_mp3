enum DisplayState {
    On,
    Off,
    Sleeping,
}

pub trait Display {
    fn turn_off(&mut self);
    fn turn_on();
    fn enter_sleep();
}
