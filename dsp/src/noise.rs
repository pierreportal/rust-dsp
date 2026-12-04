use crate::patch::Module;

#[derive(Clone, Copy)]
pub struct WhiteNoise {
    seed: u32,
}

impl WhiteNoise {
    pub fn new() -> Self {
        Self { seed: 123456789 }
    }

    pub fn next_sample(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1103515245).wrapping_add(12345);
        ((self.seed >> 16) & 0x7fff) as f32 / 32767.5 - 1.0
    }
}

impl Default for WhiteNoise {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for WhiteNoise {
    fn process(&mut self, input: f32) -> f32 {
        self.next_sample() * input
    }
}

#[derive(Clone, Copy)]
pub struct PinkNoise {
    seed: u32,
    b0: f32,
    b1: f32,
    b2: f32,
    b3: f32,
    b4: f32,
    b5: f32,
    b6: f32,
}

impl PinkNoise {
    pub fn new() -> Self {
        Self {
            seed: 123456789,
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
            b3: 0.0,
            b4: 0.0,
            b5: 0.0,
            b6: 0.0,
        }
    }

    pub fn next_sample(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1103515245).wrapping_add(12345);
        let white = ((self.seed >> 16) & 0x7fff) as f32 / 32767.5 - 1.0;
        self.b0 = 0.99886 * self.b0 + white * 0.0555179;
        self.b1 = 0.99332 * self.b1 + white * 0.0750759;
        self.b2 = 0.96900 * self.b2 + white * 0.1538520;
        self.b3 = 0.86650 * self.b3 + white * 0.3104856;
        self.b4 = 0.55000 * self.b4 + white * 0.5329522;
        self.b5 = -0.7616 * self.b5 - white * 0.0168980;
        let pink = self.b0 + self.b1 + self.b2 + self.b3 + self.b4 + self.b5 + self.b6 + white * 0.5362;
        self.b6 = white * 0.115926;
        (pink * 0.11).clamp(-1.0, 1.0)
    }
}

impl Default for PinkNoise {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for PinkNoise {
    fn process(&mut self, input: f32) -> f32 {
        self.next_sample() * input
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_noise_is_bounded() {
        let mut noise = WhiteNoise::new();
        for _ in 0..10000 {
            let s = noise.next_sample();
            assert!(s >= -1.0 && s <= 1.0);
            assert!(s.is_finite());
        }
    }

    #[test]
    fn pink_noise_is_bounded() {
        let mut noise = PinkNoise::new();
        for _ in 0..10000 {
            let s = noise.next_sample();
            assert!(s.abs() <= 1.0);
            assert!(s.is_finite());
        }
    }

    #[test]
    fn noise_is_not_all_zero() {
        let mut noise = WhiteNoise::new();
        let mut has_nonzero = false;
        for _ in 0..100 {
            if noise.next_sample().abs() > 0.01 {
                has_nonzero = true;
                break;
            }
        }
        assert!(has_nonzero);
    }
}
