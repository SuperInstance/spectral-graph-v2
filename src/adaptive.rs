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

    /// Update with new CR reading, returns signal.
    /// Uses adaptive baseline (exponential moving average of history).
    pub fn update(&mut self, cr: f64) -> Signal {
        self.history.push(cr);

        // Adaptive baseline: EMA
        let alpha = 0.1;
        let n = self.history.len();
        if n > 1 {
            self.baseline_cr = alpha * cr + (1.0 - alpha) * self.baseline_cr;
        }

        let deviation = (cr - self.baseline_cr).abs();
        let range = if self.history.len() >= 10 {
            let recent = &self.history[self.history.len().saturating_sub(10)..];
            let max_cr = recent.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let min_cr = recent.iter().cloned().fold(f64::INFINITY, f64::min);
            (max_cr - min_cr).max(0.01)
        } else {
            0.1
        };

        let normalized_deviation = deviation / range * self.sensitivity;

        if normalized_deviation < 1.0 {
            Signal::Green
        } else if normalized_deviation < 2.0 {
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
