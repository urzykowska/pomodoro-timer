use crate::settings::{self, Settings};
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Phase { Work, ShortBreak, LongBreak }

pub enum TimerState {
    Idle,
    Running {
        started: Instant,
        elapsed_before: Duration
    },
    Paused {
        elapsed: Duration
    },
}

pub struct Timer {
    pub phase: Phase,
    pub state: TimerState,
    pub completed_work_blocks: u32,
    /// Current phase duration, used so that the user would
    /// not be able to change phase duration during the phase
    phase_duration: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseFinished {
    pub finished: Phase,
    pub next: Phase,
    pub completed_work_blocks: u32,
}

impl Timer {
    pub fn new() -> Self {
        Self {
           phase: Phase::Work, 
           state: TimerState::Idle, 
           completed_work_blocks: 0,
           phase_duration: Duration::ZERO,
        }
    }

    pub fn start(&mut self, now: Instant, settings: &Settings) {
        if let TimerState::Idle = self.state {
            self.phase_duration = settings.duration_for(self.phase);
            self.state = TimerState::Running {
                started: now,
                elapsed_before: Duration::ZERO,
            }
        }
    }

    pub fn pause(&mut self, now: Instant) {
        if let TimerState::Running {started, elapsed_before} = self.state {
            self.state = TimerState::Paused {
                elapsed: elapsed_before + now.saturating_duration_since(started),
            };
        }
    }

    pub fn resume(&mut self, now: Instant) {
        if let TimerState::Paused {elapsed} = self.state {
            self.state = TimerState::Running {
                started: now,
                elapsed_before: elapsed,
            }
        }
    }

    // reset the whole timer for this session
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn skip(&mut self, now: Instant, settings: &Settings) {
        if self.phase == Phase::Work {
            // skipped work block counts as done
            self.completed_work_blocks += 1;
        }
        self.phase = self.next_phase(settings);
        self.state = TimerState::Idle;
        if settings.auto_start_next {
            self.start(now, settings);
        }
    }

    fn next_phase(&self, settings: &Settings) -> Phase{
        match self.phase {
            Phase::Work => {
                if self.completed_work_blocks % (settings.blocks_before_long) == 0 {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            _ => Phase::Work,
        }
    }

    // how much time has elapsed in the current phase
    pub fn elapsed(&self, now: Instant) -> Duration {
        match self.state {
            TimerState::Idle => Duration::ZERO,
            TimerState::Running {started, elapsed_before} => {
                elapsed_before + now.saturating_duration_since(started)
            }
            TimerState::Paused {elapsed} => elapsed,
        }
    }

    pub fn phase_duration(&self, settings: &Settings) -> Duration {
        match self.state {
            TimerState::Idle => settings.duration_for(self.phase),
            TimerState::Running { .. } | TimerState::Paused { .. } => self.phase_duration,
        }
    }

    // how much time is left until the end of the phase
    pub fn remaining(&self, now: Instant, settings: &Settings) -> Duration {
        settings.phase_duration(settings).saturating_sub(self.elapsed(now))
    }

    // function either returns finish_phase or none
    pub fn tick(&mut self, now: Instant, settings: &Settings) -> Option<PhaseFinished> {
        let is_running = matches!(self.state, TimerState::Running { .. });

        if is_running && self.remaining(now, settings) == Duration::ZERO {
            Some(self.finish_phase(now, settings))
        } else {
            None
        }
    }

    pub fn finish_phase(&mut self, now: Instant, settings: &Settings) -> PhaseFinished {
        let finished = self.phase;

        if finished == Phase::Work {
            self.completed_work_blocks += 1;
        }
        self.phase = self.next_phase(settings);
        self.state = TimerState::Idle;

        if settings.auto_start_next {
            self.start(now, settings);
        }

        PhaseFinished {
            finished,
            next: self.phase,
            completed_work_blocks: self.completed_work_blocks,
        }
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}