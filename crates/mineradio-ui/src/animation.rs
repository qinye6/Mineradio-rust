#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimatedValue {
    current: f32,
    target: f32,
    speed: f32,
}

impl AnimatedValue {
    pub fn new(initial: f32) -> Self {
        Self {
            current: initial,
            target: initial,
            speed: 12.0,
        }
    }

    pub fn current(&self) -> f32 {
        self.current
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target.clamp(0.0, 1.0);
    }

    pub fn tick(&mut self, delta_seconds: f32) {
        let blend = 1.0 - (-self.speed * delta_seconds).exp();
        self.current += (self.target - self.current) * blend;
        if (self.current - self.target).abs() < 0.001 {
            self.current = self.target;
        }
    }
}
