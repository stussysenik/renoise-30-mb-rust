/// A single synthesizer voice with oscillator + ADSR envelope.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Waveform {
    Sine,
    Saw,
    Square,
    Triangle,
    Noise,
}

#[derive(Debug, Clone)]
pub struct Voice {
    pub waveform: Waveform,
    pub phase: f64,
    pub phase_increment: f64,
    pub sample_rate: f64,
    pub frequency: f64,
    pub velocity: f32,
    pub active: bool,

    // ADSR envelope
    pub env_stage: EnvStage,
    pub env_level: f64,
    pub attack_rate: f64,
    pub decay_rate: f64,
    pub sustain_level: f64,
    pub release_rate: f64,

    // Filter
    pub cutoff: f64,
    pub resonance: f64,
    pub filter_state: [f64; 4], // 2-pole filter state
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnvStage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

impl Voice {
    pub fn new(sample_rate: f64) -> Self {
        Voice {
            waveform: Waveform::Saw,
            phase: 0.0,
            phase_increment: 0.0,
            sample_rate,
            frequency: 440.0,
            velocity: 1.0,
            active: false,
            env_stage: EnvStage::Idle,
            env_level: 0.0,
            attack_rate: 0.002,
            decay_rate: 0.005,
            sustain_level: 0.7,
            release_rate: 0.008,
            cutoff: 1.0,
            resonance: 0.0,
            filter_state: [0.0; 4],
        }
    }

    pub fn note_on(&mut self, freq: f64, velocity: u8) {
        self.frequency = freq;
        self.velocity = velocity as f32 / 127.0;
        self.phase_increment = freq / self.sample_rate;
        self.phase = 0.0;
        self.active = true;
        self.env_stage = EnvStage::Attack;
        self.env_level = 0.0;
    }

    pub fn note_off(&mut self) {
        if self.env_stage != EnvStage::Idle {
            self.env_stage = EnvStage::Release;
        }
    }

    pub fn set_waveform(&mut self, wf: Waveform) {
        self.waveform = wf;
    }

    pub fn set_adsr(&mut self, a: f64, d: f64, s: f64, r: f64) {
        // Convert seconds to per-sample rates
        self.attack_rate = if a > 0.0 { 1.0 / (a * self.sample_rate) } else { 1.0 };
        self.decay_rate = if d > 0.0 { 1.0 / (d * self.sample_rate) } else { 1.0 };
        self.sustain_level = s.clamp(0.0, 1.0);
        self.release_rate = if r > 0.0 { 1.0 / (r * self.sample_rate) } else { 1.0 };
    }

    fn oscillator_sample(&mut self) -> f64 {
        let s = match self.waveform {
            Waveform::Sine => (self.phase * std::f64::consts::TAU).sin(),
            Waveform::Saw => 2.0 * self.phase - 1.0,
            Waveform::Square => if self.phase < 0.5 { 1.0 } else { -1.0 },
            Waveform::Triangle => {
                if self.phase < 0.5 {
                    4.0 * self.phase - 1.0
                } else {
                    3.0 - 4.0 * self.phase
                }
            }
            Waveform::Noise => fastrand::f64() * 2.0 - 1.0,
        };
        self.phase += self.phase_increment;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        s
    }

    fn process_envelope(&mut self) {
        match self.env_stage {
            EnvStage::Idle => self.env_level = 0.0,
            EnvStage::Attack => {
                self.env_level += self.attack_rate;
                if self.env_level >= 1.0 {
                    self.env_level = 1.0;
                    self.env_stage = EnvStage::Decay;
                }
            }
            EnvStage::Decay => {
                self.env_level -= self.decay_rate;
                if self.env_level <= self.sustain_level {
                    self.env_level = self.sustain_level;
                    self.env_stage = EnvStage::Sustain;
                }
            }
            EnvStage::Sustain => {
                self.env_level = self.sustain_level;
            }
            EnvStage::Release => {
                self.env_level -= self.release_rate;
                if self.env_level <= 0.0 {
                    self.env_level = 0.0;
                    self.env_stage = EnvStage::Idle;
                    self.active = false;
                }
            }
        }
    }

    pub fn process(&mut self) -> f32 {
        if !self.active {
            return 0.0;
        }

        self.process_envelope();
        if !self.active {
            return 0.0;
        }

        let raw = self.oscillator_sample();
        let env = self.env_level;
        let vel = self.velocity;

        // Apply filter (simple state-variable filter)
        let sample = if self.cutoff < 1.0 {
            self.svfilter(raw)
        } else {
            raw
        };

        (sample * env * vel as f64) as f32
    }

    fn svfilter(&mut self, input: f64) -> f64 {
        let f = 2.0 * (std::f64::consts::PI * self.cutoff * self.frequency / self.sample_rate).sin();
        let q = 1.0 - self.resonance;

        let low = self.filter_state[1] + f * self.filter_state[0];
        let high = input - low - q * self.filter_state[0];
        let band = f * high + self.filter_state[0];
        let notch = low + high;

        self.filter_state[0] = band;
        self.filter_state[1] = low;

        // Mix low and band
        let out = low * self.cutoff + band * (1.0 - self.cutoff);
        out.clamp(-1.0, 1.0)
    }
}


