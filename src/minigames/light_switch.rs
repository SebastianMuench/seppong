use super::ChallengeOutcome;
use crate::settings::Language;
use macroquad::rand;

pub const LIMIT: f32 = 20.0;
const WIN_REVEAL: f32 = 1.1;
const INSULT_DURATION: f32 = 3.6;
const FADE: f32 = 1.8;
const DARK: f32 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Left,
    Right,
    Skip,
}

use Answer::*;

const PROMPTS: &[(Answer, &str, &str)] = &[
    (
        Left,
        "Mach draußen das Licht an!",
        "Turn on the outside light!",
    ),
    (
        Left,
        "Mach draußen das Licht aus!",
        "Turn off the outside light!",
    ),
    (
        Left,
        "Ich seh draußen nichts!",
        "I can't see a thing outside!",
    ),
    (
        Left,
        "Beleuchtest du den ganzen Garten?!",
        "Lighting up the whole garden?!",
    ),
    (
        Left,
        "Mach mal Licht auf der Terrasse!",
        "Light up the patio!",
    ),
    (
        Right,
        "Mach drinnen das Licht an!",
        "Turn on the inside light!",
    ),
    (
        Right,
        "Mach drinnen das Licht aus!",
        "Turn off the inside light!",
    ),
    (
        Right,
        "Hier drin ist es stockdunkel!",
        "It's pitch black in here!",
    ),
    (
        Right,
        "Ich will hier drin schlafen!",
        "I'm trying to sleep in here!",
    ),
    (
        Right,
        "Mach mal Licht im Clubhaus!",
        "Lights on in the clubhouse!",
    ),
    (Skip, "Lass das Licht so!", "Leave the lights as they are!"),
    (Skip, "Finger weg!", "Hands off!"),
    (Skip, "Passt schon, danke!", "It's fine, thanks!"),
    (Skip, "Fass bloß nichts an!", "Don't touch anything!"),
    (
        Skip,
        "Wehe, du drückst jetzt irgendwas!",
        "Don't you dare flip a switch!",
    ),
];

const INSULTS: &[(&str, &str)] = &[
    ("DU HAST NICHTS DRAUF.", "YOU SUCK."),
    ("NICHT DIE HELLSTE BIRNE.", "NOT THE BRIGHTEST BULB."),
    ("DU HATTEST EINE AUFGABE.", "YOU HAD ONE JOB."),
    (
        "ZWEI SCHALTER. ZU VIEL VERLANGT?",
        "TWO SWITCHES. TOO MUCH TO ASK?",
    ),
    ("ABSOLUTE GLANZLEISTUNG.", "ABSOLUTELY BRILLIANT."),
    ("MACH LIEBER WIEDER BIER AUF.", "STICK TO OPENING BEERS."),
    ("HAT DEIN BETREUER HEUTE FREI?", "IS YOUR CARER OFF TODAY?"),
    ("DIR FEHLT DAS TALENT.", "SKILL ISSUE."),
    ("DER SCHALTER HAT GEWONNEN.", "THE SWITCH WON."),
    (
        "DU BIST DER GRUND FÜR BEDIENUNGSANLEITUNGEN.",
        "YOU'RE WHY WE NEED INSTRUCTION MANUALS.",
    ),
    (
        "STROM IST AUCH NICHT SO DEINS.",
        "ELECTRICITY ISN'T YOUR THING EITHER.",
    ),
    ("GEHIRN AUS. LICHT AUS.", "BRAIN OFF. LIGHTS OFF."),
    ("STARK. RICHTIG STARK.", "GREAT. JUST GREAT."),
];

#[derive(Clone, Copy)]
pub struct Challenge {
    prompt: usize,
    pub elapsed: f32,
    pub result: Option<ChallengeOutcome>,
    pub answer: Option<Answer>,
    pub selected: Option<Answer>,
    pub insult: usize,
}

impl Challenge {
    pub fn new() -> Self {
        Self {
            prompt: rand::gen_range(0, PROMPTS.len()),
            elapsed: 0.,
            result: None,
            answer: None,
            selected: None,
            insult: rand::gen_range(0, INSULTS.len()),
        }
    }
    pub fn question(self, lang: Language) -> &'static str {
        let (_, de, en) = PROMPTS[self.prompt];
        lang.pick(de, en)
    }
    pub fn correct(self) -> Answer {
        PROMPTS[self.prompt].0
    }

    pub fn keyboard_answer(&mut self, choice: Option<Answer>, confirm: bool) -> Option<Answer> {
        if let Some(choice) = choice {
            self.selected = Some(choice);
        } else if confirm {
            return self.selected;
        }
        None
    }

    pub fn advance(&mut self, answer: Option<Answer>, dt: f32) -> ChallengeOutcome {
        use ChallengeOutcome::*;
        self.elapsed += dt;
        if let Some(result) = self.result {
            let duration = if result == Lost {
                INSULT_DURATION
            } else {
                WIN_REVEAL
            };
            return if self.elapsed >= duration {
                result
            } else {
                Running
            };
        }
        if answer.is_some() || self.elapsed >= LIMIT {
            self.answer = answer;
            self.result = Some(if self.elapsed <= LIMIT && answer == Some(self.correct()) {
                Won
            } else {
                Lost
            });
            self.elapsed = 0.;
        }
        Running
    }
}

pub fn insult(i: usize, lang: Language) -> &'static str {
    let (de, en) = INSULTS[i];
    lang.pick(de, en)
}

#[derive(Clone, Copy)]
pub struct Blackout {
    start: f64,
    remarks: [usize; 4],
}

impl Blackout {
    pub fn new(start: f64, mut last: usize) -> Self {
        let remarks = std::array::from_fn(|_| {
            last = (last + rand::gen_range(1, INSULTS.len())) % INSULTS.len();
            last
        });
        Self { start, remarks }
    }

    pub fn expired(&self, now: f64) -> bool {
        now - self.start >= 20.
    }

    pub fn frame(&self, now: f64) -> Option<(f32, Option<usize>)> {
        let elapsed = now - self.start;
        if elapsed < 0. || self.expired(now) {
            return None;
        }
        let t = (elapsed % 5.) as f32;
        // Mirror the fade around the brief blackout, then leave a second of full light.
        let dip = FADE * 2. + DARK;
        if t >= dip {
            return None;
        }
        let edge = t.min(dip - t);
        let alpha = (edge / FADE).min(1.);
        let caption_start = (dip - INSULT_DURATION) / 2.;
        let remark = (edge >= caption_start).then_some(self.remarks[(elapsed / 5.) as usize]);
        Some((alpha, remark))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ChallengeOutcome::*;
    #[test]
    fn one_press_resolves_each_prompt_once() {
        assert_eq!(PROMPTS.len(), 15);
        for prompt in 0..15 {
            for answer in [Left, Right, Skip] {
                let mut c = Challenge {
                    prompt,
                    ..Challenge::new()
                };
                let expected = if [Left, Right, Skip][prompt / 5] == answer {
                    Won
                } else {
                    Lost
                };
                assert_eq!(c.advance(Some(answer), 0.2), Running);
                let duration = if expected == Won { 1.1 } else { 3.6 };
                assert_eq!(c.advance(Some(Skip), duration - 0.1), Running);
                assert_eq!(c.advance(None, 0.11), expected);
            }
        }
        let mut c = Challenge {
            prompt: 10,
            ..Challenge::new()
        };
        c.advance(None, LIMIT);
        assert_eq!(c.advance(Some(Skip), 3.5), Running);
        assert_eq!(c.advance(None, 0.1), Lost);
    }

    #[test]
    fn keyboard_choice_waits_for_confirmation() {
        let mut c = Challenge {
            prompt: 10,
            ..Challenge::new()
        };
        assert_eq!(c.keyboard_answer(None, true), None);
        assert_eq!(c.keyboard_answer(Some(Left), false), None);
        assert_eq!(c.selected, Some(Left));
        let answer = c.keyboard_answer(Some(Skip), true);
        assert_eq!(answer, None);
        c.advance(answer, 0.1);
        assert_eq!(c.result, None);
        assert_eq!(c.answer, None);
        let answer = c.keyboard_answer(None, true);
        assert_eq!(answer, Some(Skip));
        c.advance(answer, 0.1);
        assert_eq!(c.result, Some(Won));
    }

    #[test]
    fn answer_window_lasts_twenty_seconds() {
        let mut c = Challenge::new();
        assert_eq!(c.advance(None, 19.5), Running);
        assert_eq!(c.result, None);

        let mut timeout = c;
        c.advance(Some(c.correct()), 0.4);
        assert_eq!(c.result, Some(Won));
        timeout.advance(None, 0.5);
        assert_eq!(timeout.result, Some(Lost));
    }

    #[test]
    fn prompts_and_remarks_follow_the_selected_language() {
        use Language::{English, German};

        let mut c = Challenge::new();
        for (i, &(_, de, en)) in PROMPTS.iter().enumerate() {
            c.prompt = i;
            assert_ne!(de, en);
            assert_eq!(c.question(German), de);
            assert_eq!(c.question(English), en);
        }
        for (i, &(de, en)) in INSULTS.iter().enumerate() {
            assert_ne!(de, en);
            assert_eq!(insult(i, German), de);
            assert_eq!(insult(i, English), en);
        }
    }

    #[test]
    fn four_cycles_then_normal_light() {
        let b = Blackout::new(4., 2);
        assert_ne!(b.remarks[0], 2);
        assert!(b.remarks.windows(2).all(|p| p[0] != p[1]));
        for i in 0..4 {
            let start = 4. + 5. * i as f64;
            for (dt, opacity) in [
                (0.0, 0.),
                (0.1, 0.1 / 1.8),
                (0.21, 0.21 / 1.8),
                (0.9, 0.5),
                (1.8, 1.),
                (2.2, 1.),
                (3.1, 0.5),
                (3.79, 0.21 / 1.8),
                (3.9, 0.1 / 1.8),
            ] {
                let (a, line) = b.frame(start + dt).unwrap();
                assert!((a - opacity).abs() < 0.001);
                let visible = (0.2..3.8).contains(&dt);
                assert_eq!(line, visible.then_some(b.remarks[i]));
            }
            assert!(b.frame(start + 4.).is_none());
            assert!(b.frame(start + 4.99).is_none());
        }
        assert!(b.frame(24.).is_none());
    }
}
