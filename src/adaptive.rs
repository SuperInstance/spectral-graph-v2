/// Signal from adaptive threshold monitoring.
#[derive(Debug, Clone, PartialEq)]
pub enum Signal {
    Green,  // CR within normal bounds
    Yellow, // CR drifting away from baseline
    Red,    // CR significantly deviated — alarm
}

/// Adaptive threshold that tracks CR baseline and detects anomalies.
#[derive(Debug, Clone)]
pub struct AdaptiveThreshold {
    pub baseline_cr: f64,
    pub history: Vec<f64>,
    pub sensitivity: f64,
}

impl AdaptiveThreshold {
    pub fn new(baseline_cr: f64) -> Self {
        AdaptiveThreshold {
            baseline_cr,
            history: vec![baseline_cr],
            sensitivity: 1.0,
        }
    }

    /// Judges a new reading against the baseline and range of the readings
    /// before it, then takes it into the baseline (an exponential moving
    /// average). A reading that is not a finite number is `Red` and is not
    /// recorded.
    pub fn update(&mut self, cr: f64) -> Signal {
        if !cr.is_finite() {
            return Signal::Red;
        }
        let range = if self.history.len() >= 10 {
            let recent = &self.history[self.history.len() - 10..];
            let max_cr = recent.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let min_cr = recent.iter().cloned().fold(f64::INFINITY, f64::min);
            (max_cr - min_cr).max(0.01)
        } else {
            0.1
        };
        let deviation = (cr - self.baseline_cr).abs();
        let normalized_deviation = deviation / range * self.sensitivity;

        self.history.push(cr);
        let alpha = 0.1;
        self.baseline_cr = alpha * cr + (1.0 - alpha) * self.baseline_cr;

        // NaN and negative values fail both tests and read as Red.
        if (0.0..1.0).contains(&normalized_deviation) {
            Signal::Green
        } else if (0.0..2.0).contains(&normalized_deviation) {
            Signal::Yellow
        } else {
            Signal::Red
        }
    }

    /// How much the baseline has drifted from the original value.
    pub fn drift(&self) -> f64 {
        if self.history.is_empty() {
            return 0.0;
        }
        (self.baseline_cr - self.history[0]).abs()
    }

    /// Reset when the ecosystem fundamentally changed.
    pub fn reset(&mut self) {
        if let Some(&last) = self.history.last() {
            self.baseline_cr = last;
        }
        self.history.clear();
    }
}
