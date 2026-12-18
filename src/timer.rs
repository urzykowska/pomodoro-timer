use crate::settings::Settings;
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
    /// How long the finished phase was (used for statistics).
    pub duration: Duration,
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

    /// Resets the whole timer for this session.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Ends the current phase early. A skipped work block still counts towards
    /// the long break, but no event is returned, so it doesn't go into statistics.
    pub fn skip(&mut self, now: Instant, settings: &Settings) {
        self.finish_phase(now, settings);
    }

    fn next_phase(&self, settings: &Settings) -> Phase{
        match self.phase {
            Phase::Work => {
                // max(1): a 0 from a broken settings file must not divide by zero
                if self.completed_work_blocks % settings.blocks_before_long.max(1) == 0 {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            _ => Phase::Work,
        }
    }

    /// How much time has elapsed in the current phase.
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

    /// How much time is left until the end of the phase.
    pub fn remaining(&self, now: Instant, settings: &Settings) -> Duration {
        self.phase_duration(settings).saturating_sub(self.elapsed(now))
    }

    /// Ends the phase when its time is up; returns the event, or `None`.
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
        let duration = self.phase_duration(settings);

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
            duration,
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
#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        Settings {
            work_min: 25,
            short_break_min: 5,
            long_break_min: 15,
            blocks_before_long: 2,
            auto_start_next: false,
        }
    }

    fn mins(m: u64) -> Duration {
        Duration::from_secs(m * 60)
    }

    #[test]
    fn pause_does_not_count_paused_time() {
        let s = settings();
        let t0 = Instant::now();
        let mut timer = Timer::new();

        timer.start(t0, &s);
        timer.pause(t0 + mins(10));
        // 30 minutes of pause
        timer.resume(t0 + mins(40));

        assert_eq!(timer.remaining(t0 + mins(40), &s), mins(15));
    }

    #[test]
    fn tick_finishes_phase_exactly_once() {
        let s = settings();
        let t0 = Instant::now();
        let mut timer = Timer::new();
        timer.start(t0, &s);

        assert!(timer.tick(t0 + mins(24), &s).is_none());
        let event = timer.tick(t0 + mins(25), &s).expect("phase should end");
        assert_eq!(event.finished, Phase::Work);
        assert_eq!(event.duration, mins(25));
        // Auto-start is off, so the timer waits and nothing happens on the next tick.
        assert!(timer.tick(t0 + mins(26), &s).is_none());
    }

    #[test]
    fn long_break_after_n_work_blocks() {
        let s = settings(); // long break every 2 blocks
        let now = Instant::now();
        let mut timer = Timer::new();

        timer.skip(now, &s); // work 1 done
        assert_eq!(timer.phase, Phase::ShortBreak);
        timer.skip(now, &s);
        assert_eq!(timer.phase, Phase::Work);
        timer.skip(now, &s); // work 2 done
        assert_eq!(timer.phase, Phase::LongBreak);
    }

    #[test]
    fn actions_in_wrong_state_do_nothing() {
        let s = settings();
        let t0 = Instant::now();
        let mut timer = Timer::new();

        timer.pause(t0); // idle → still idle
        assert!(matches!(timer.state, TimerState::Idle));
        timer.resume(t0);
        assert!(matches!(timer.state, TimerState::Idle));

        timer.start(t0, &s);
        timer.start(t0 + mins(5), &s); // already running → time keeps going
        assert_eq!(timer.elapsed(t0 + mins(5)), mins(5));
    }

    #[test]
    fn changing_settings_mid_phase_does_not_change_it() {
        let mut s = settings();
        let t0 = Instant::now();
        let mut timer = Timer::new();
        timer.start(t0, &s);

        s.work_min = 1;
        assert_eq!(timer.remaining(t0 + mins(5), &s), mins(20));
    }

    #[test]
    fn zero_blocks_before_long_does_not_panic() {
        let mut s = settings();
        s.blocks_before_long = 0;
        let mut timer = Timer::new();
        timer.skip(Instant::now(), &s);
    }
}