use color_eyre::Result;
use crossterm::{execute, clipboard::CopyToClipboard};
use ratatui::widgets::ListState;
use strum_macros::Display;
use rand::{rngs::ThreadRng, seq::IndexedRandom};
use crate::words::{read_adjectives, read_nouns, read_verbs, Adjective, Countability, Noun, Transitivity, Verb};

#[derive(Debug)]
pub struct App {
    pub should_quit: bool,

    nouns: Vec<Noun>,
    verbs: Vec<Verb>,
    adjectives: Vec<Adjective>,

    pub subject: Subject,
    pub object: Object,

    pub time: Time,
    pub aspect: Aspect,
    pub mood: Mood,
    pub adjective_options: AdjectiveOptions,
    pub article: Article,
    pub voice: Voice,

    // this should be actually called polarity.
    // but i cant be bothered to change it
    pub question: bool,
    pub negative: bool,

    pub sentences: Vec<String>,
    pub sentence_state: ListState,

    pub counter: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub enum Time {
    #[default]
    Present,
    Past,
    Future,
}

#[derive(Clone, Copy, Debug, Default)]
pub enum Aspect {
    #[default]
    Simple,
    Continuous,
    Perfect,
    PerfectContinuous,
}

#[derive(Clone, Copy, Debug, Default)]
pub enum Mood {
    #[default]
    Indicative, // what we usually use
    Conditional, // using "would"
    Imperative // pretty special case, like ordering 'you' to do smth
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum AdjectiveOptions {
    #[default]
    None,
    Subject,
    Object,
    Both,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Article {
    #[default]
    Definite,
    Indefinite,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Voice {
    #[default]
    Active,
    Passive,
}

#[derive(Clone, Copy, Debug, Default, Display, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub enum Subject {
    #[default]
    Noun,
    #[strum(serialize = "I")]
    I,
    You, He, She, It, We, They,
}

#[derive(Clone, Copy, Debug, Default, Display, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub enum Object {
    #[default]
    Noun,
    Reflexive,
    Me, You, Him, Her, It, Us, Them,
}

const REFLEXIVE_VERBS: [&str; 13] = [
    "wash", "hurt", "cut", "enjoy", "introduce", "blame", "teach",
    "prepare", "protect", "defend", "express", "see", "help",
];

pub struct VerbPhrase {
    operator: Option<String>, // "has", "was", "will"; None for present/past simple
    rest: String,             // "eaten", "been eating", "have been eating"; or "eats"/"ate"
}
impl VerbPhrase{
    pub fn new(op: Option<String>, rest: String) -> Self {
        Self { operator: op, rest: rest }
    }
}

impl std::fmt::Display for VerbPhrase {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match &self.operator {
            Some(op) => write!(f, "{} {}", op, self.rest),
            None => write!(f, "{}", self.rest),
        }
    }
}

impl App {
    pub fn new() -> Result<Self> {
        Ok(Self {
            should_quit: false,
            nouns: read_nouns()?,
            verbs: read_verbs()?,
            adjectives: read_adjectives()?,
            subject: Subject::default(),
            object: Object::default(),
            time: Time::default(),
            aspect: Aspect::default(),
            mood: Mood::default(),
            adjective_options: AdjectiveOptions::default(),
            article: Article::default(),
            voice: Voice::default(),
            question: false,
            negative: false,
            sentences: vec!["The Example Is Sentenced".to_string()],
            sentence_state: ListState::default(),
            counter: 0,
        })
    }

    pub fn tick(&self) {}

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn scroll_aspect(&mut self) {
        use Aspect::*;
        self.aspect = match self.aspect {
            Simple => Continuous,
            Continuous => Perfect,
            Perfect => PerfectContinuous,
            PerfectContinuous => Simple,
        }
    }

    pub fn scroll_time(&mut self) {
        use Time::*;
        self.time = match self.time {
            Present => Past,
            Past => Future,
            Future => Present,
        }
    }

    pub fn scroll_mood(&mut self) {
        use Mood::*;
        self.mood = match self.mood {
            Indicative => Conditional,
            Conditional => Imperative,
            Imperative => Indicative,
        }
    }

    pub fn scroll_subject(&mut self) {
        use Subject::*;
        self.subject = match self.subject {
            Noun => I,
            I => You,
            You => He,
            He => She,
            She => It,
            It => We,
            We => They,
            They => Noun
        }
    }

    pub fn scroll_object(&mut self) {
        use Object::*;
        self.object = match self.object {
            Noun => Reflexive,
            Reflexive => Me,
            Me => You,
            You => Him,
            Him => Her,
            Her => It,
            It => Us,
            Us => Them,
            Them => Noun,
        }
    }

    pub fn scroll_adjective_options(&mut self) {
        use AdjectiveOptions::*;
        self.adjective_options = match self.adjective_options {
            None => Subject,
            Subject => Object,
            Object => Both,
            Both => None,
        }
    }

    pub fn switch_article(&mut self) {
        self.article = match self.article {
            Article::Definite => Article::Indefinite,
            Article::Indefinite => Article::Definite,
        }
    }

    pub fn switch_voice(&mut self) {
        self.voice = match self.voice {
            Voice::Active => Voice::Passive,
            Voice::Passive => Voice::Active,
        }
    }

    pub fn switch_sentence_type(&mut self) {
        self.question = !self.question
    }
    
    pub fn switch_negative(&mut self) {
        self.negative = !self.negative
    }

    pub fn copy_to_clipboard(&mut self) -> Result<()> {
        let Some(sentence): Option<&String> = self.sentence_state
            .selected()
            .and_then(|i| self.sentences.get(i)) else {
                return Ok(());
            };
        execute!(std::io::stdout(), CopyToClipboard::to_clipboard_from(sentence))?;
        Ok(())
    }

    pub fn generate_sentence(&mut self) {
        let mut rng = rand::rng();

        let verb = self.pick_verb(&mut rng);
        let subject = self.generate_subject(&mut rng);
        let object = self.generate_object(verb, &mut rng);

        // everything before the object, and the final punctuation
        let (start, end) = match self.mood {
            Mood::Imperative => self.imperative_start(verb),
            _ => self.clause_start(verb, &subject),
        };

        let sentence = match object {
            Some(o) => format!("{start} {o}{end}"),
            None => format!("{start}{end}"),
        };
        self.sentences.push(sentence);
        self.sentence_state.select_last();
    }

    fn pick_verb(&self, rng: &mut ThreadRng) -> &Verb {
        if self.voice == Voice::Passive {
            *self.verbs.iter()
                    .filter(|v| !matches!(v.transitivity, Transitivity::Intransitive))
                    .collect::<Vec<_>>()
                    .choose(rng)
                    .unwrap()
        } else if self.object == Object::Reflexive {
            *self.verbs.iter()
                    .filter(|v| REFLEXIVE_VERBS.contains(&v.base.as_str()))
                    .collect::<Vec<_>>()
                    .choose(rng)
                    .unwrap()
        } else {
            self.verbs.choose(rng).unwrap()
        }
    }

    fn generate_subject(&self, rng: &mut ThreadRng) -> String {
        if self.subject != Subject::Noun {
            return self.subject.to_string();
        }
        let noun = *self.nouns.iter()
                    .filter(|n| !matches!(n.countability, Countability::PluralOnly))
                    .collect::<Vec<_>>()
                    .choose(rng)
                    .unwrap();
        let adj = matches!(self.adjective_options, AdjectiveOptions::Subject | AdjectiveOptions::Both)
            .then(|| self.adjectives.choose(rng).unwrap());
        noun_phrase(self.article, noun, adj)
    }

    fn generate_object(&self, verb: &Verb, rng: &mut ThreadRng) -> Option<String> {
        if self.voice == Voice::Passive || matches!(verb.transitivity, Transitivity::Intransitive) {
            return None;
        }
        Some(match self.object {
            Object::Noun => {
                let noun = self.nouns.choose(rng).unwrap();
                let adj = matches!(self.adjective_options, AdjectiveOptions::Object | AdjectiveOptions::Both)
                    .then(|| self.adjectives.choose(rng).unwrap());
                noun_phrase(self.article, noun, adj)
            }
            Object::Reflexive => reflexive_pronoun(self.subject, self.mood).to_string(),
            pronoun => pronoun.to_string(),
        })
    }

    // this case needs separatle handling because uhhh its annoying and simple enough
    fn imperative_start(&self, verb: &Verb) -> (String, &'static str) {
        let base = if self.voice == Voice::Passive {
            format!("be {}", verb.past_participle)
        } else {
            verb.base.clone()
        };
        if self.negative {
            (format!("Don't {base}"), "!")
        } else {
            (capitalize(&base), "!")
        }
    }

    /// Indicative / conditional: statement, negative, question, negative question.
    fn clause_start(&self, verb: &Verb, subject: &str) -> (String, &'static str) {
        let verb_phrase = self.verb_phrase(verb);
        let rest = &verb_phrase.rest;

        if !self.question && !self.negative {
            return (format!("{} {verb_phrase}", capitalize(subject)), ".");
        }
        let op = verb_phrase
            .operator
            .as_deref()
            .expect("questions/negatives always have an operator");
        match (self.question, self.negative) {
            (false, true) => (format!("{} {op} not {rest}", capitalize(subject)), "."),
            (true, false) => (format!("{} {subject} {rest}", capitalize(op)), "?"),
            (true, true) => (format!("{} {subject} {rest}", capitalize(&negate_operator(op))), "?"),
            (false, false) => unreachable!("handled above"),
        }
    }

    fn verb_phrase(&self, v: &Verb) -> VerbPhrase {
        use {Aspect::*, Time::*, Mood::*};
        let subject = self.subject;
        let needs_do = self.question || self.negative;
        let passive = self.voice == Voice::Passive;

        // handling 1st vs 3rd person
        let third = matches!(subject, Subject::Noun | Subject::He | Subject::She | Subject::It);
        let does = if third { "does" } else { "do" };
        let has = if third { "has" } else { "have" };
        let is = match subject {
            Subject::I => "am",
            _ if third => "is",
            _ => "are",
        };
        let was = if third || subject == Subject::I { "was" } else { "were" };
        let present = if third { &v.third_singular } else { &v.base };

        if passive {
            let pp = &v.past_participle;
            let (op, rest) = match (self.mood, self.time, self.aspect) {
                (Conditional, _, Simple) => ("would", format!("be {pp}")),
                (Conditional, _, Continuous) => ("would", format!("be being {pp}")),
                (Conditional, _, Perfect) => ("would", format!("have been {pp}")),
                (Conditional, _, PerfectContinuous) => ("would", format!("have been being {pp}")),

                (Indicative, Present, Simple) => (is, pp.clone()),
                (Indicative, Past, Simple) => (was, pp.clone()),
                (Indicative, Future, Simple) => ("will", format!("be {pp}")),

                (Indicative, Present, Continuous) => (is, format!("being {pp}")),
                (Indicative, Past, Continuous) => (was, format!("being {pp}")),
                (Indicative, Future, Continuous) => ("will", format!("be being {pp}")),

                (Indicative, Present, Perfect) => (has, format!("been {pp}")),
                (Indicative, Past, Perfect) => ("had", format!("been {pp}")),
                (Indicative, Future, Perfect) => ("will", format!("have been {pp}")),

                (Indicative, Present, PerfectContinuous) => (has, format!("been being {pp}")),
                (Indicative, Past, PerfectContinuous) => ("had", format!("been being {pp}")),
                (Indicative, Future, PerfectContinuous) => ("will", format!("have been being {pp}")),

                (Imperative, _, _) => unreachable!(),
            };
            return VerbPhrase::new(Some(op.into()), rest);
        }

        match (self.mood, self.time, self.aspect) {
            (Conditional, _, Simple) => VerbPhrase::new(Some("would".into()), v.base.clone()),
            (Conditional, _, Continuous) => VerbPhrase::new(Some("would".into()), format!("be {}", v.ing)),
            (Conditional, _, Perfect) => VerbPhrase::new(Some("would".into()), format!("have {}", v.past_participle)),
            (Conditional, _, PerfectContinuous) => VerbPhrase::new(Some("would".into()), format!("have been {}", v.ing)),
            
            (Indicative, Present, Simple) if needs_do => VerbPhrase::new(Some(does.into()), v.base.clone()),
            (Indicative, Past, Simple) if needs_do => VerbPhrase::new(Some("did".into()), v.base.clone()),
            (Indicative, Present, Simple) => VerbPhrase::new(None, present.clone()),
            (Indicative, Past, Simple) => VerbPhrase::new(None, v.past.clone()),
            (Indicative, Future, Simple) => VerbPhrase::new(Some("will".into()), v.base.clone()),
            
            (Indicative, Present, Continuous) => VerbPhrase::new(Some(is.into()), v.ing.clone()),
            (Indicative, Past, Continuous) => VerbPhrase::new(Some(was.into()), v.ing.clone()),
            (Indicative, Future, Continuous) => VerbPhrase::new(Some("will".into()), format!("be {}", v.ing)),
            
            (Indicative, Present, Perfect) => VerbPhrase::new(Some(has.into()), v.past_participle.clone()),
            (Indicative, Past, Perfect) => VerbPhrase::new(Some("had".into()), v.past_participle.clone()),
            (Indicative, Future, Perfect) => VerbPhrase::new(Some("will".into()), format!("have {}", v.past_participle)),
            
            (Indicative, Present, PerfectContinuous) => VerbPhrase::new(Some(has.into()), format!("been {}", v.ing)),
            (Indicative, Past, PerfectContinuous) => VerbPhrase::new(Some("had".into()), format!("been {}", v.ing)),
            (Indicative, Future, PerfectContinuous) => VerbPhrase::new(Some("will".into()), format!("have been {}", v.ing)),
        
            // handled in generate_sentence
            (Imperative, _, _) => unreachable!()
        }
    }
}


fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

// <article> <adjective> noun, a/an is decided by the word right after it
fn noun_phrase(article: Article, noun: &Noun, adj: Option<&Adjective>) -> String {
    let words = match adj {
        Some(a) => format!("{} {}", a.adjective, noun.noun),
        None => noun.noun.clone(),
    };
    let use_an = adj.map_or(noun.use_an, |a| a.use_an);
    match (article, &noun.countability) {
        (Article::Definite, _) => format!("the {words}"),
        (Article::Indefinite, Countability::Uncountable | Countability::PluralOnly) => words,
        (Article::Indefinite, _) if use_an => format!("an {words}"),
        (Article::Indefinite, _) => format!("a {words}"),
    }
}

/// Noun subjects get singular "themselves" and imperative has an implied "you"
fn reflexive_pronoun(subject: Subject, mood: Mood) -> &'static str {
    if matches!(mood, Mood::Imperative) {
        return "yourself";
    }
    match subject {
        Subject::I => "myself",
        Subject::You => "yourself",
        Subject::He => "himself",
        Subject::She => "herself",
        Subject::It => "itself",
        Subject::We => "ourselves",
        Subject::They | Subject::Noun => "themselves",
    }
}

fn negate_operator(op: &str) -> String {
    match op {
        "will" => "won't".to_string(),
        "am" => "aren't".to_string(),
        _ => format!("{op}n't"),
    }
}
