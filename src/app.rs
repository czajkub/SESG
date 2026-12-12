use color_eyre::Result;
use strum_macros::Display;
use rand::seq::IndexedRandom;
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

    // this should be actually called polarity.
    // but i cant be bothered to change it
    pub question: bool,
    pub negative: bool,

    pub sentences: Vec<String>,


    // TODO: subject options
    // default - "the" + singular noun, skip plural only

    // TODO: object
    // "the" + singular noun if transitive or ambi; none if intransitive

    // So: default sentence without completed todos for now is
    // the <subject> <verb_phrase> the <object>
    //(this is actually not true anymore but idc)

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
    Me, You, Him, Her, It, Us, Them,
}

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
            question: false,
            negative: false,
            sentences: vec!["The Example Is Sentenced".to_string()],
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
            Noun => Me,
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

    pub fn switch_sentence_type(&mut self) {
        self.question = !self.question
    }
    
    pub fn switch_negative(&mut self) {
        self.negative = !self.negative
    }

    pub fn generate_sentence(&mut self) {
        let mut rng = rand::rng();

        let subject = if self.subject == Subject::Noun {
            let noun = *self.nouns.iter()
                        .filter(|n| !matches!(n.countability, Countability::PluralOnly))
                        .collect::<Vec<_>>()
                        .choose(&mut rng)
                        .unwrap();
            use AdjectiveOptions::{Subject, Both};
            let adj = (self.adjective_options == Subject || self.adjective_options == Both)
                .then(|| self.adjectives.choose(&mut rng).unwrap());
            noun_phrase(self.article, noun, adj)
        } else {
            self.subject.to_string()
        };
        

        let verb = self.verbs.choose(&mut rng)
                    .unwrap_or(self.verbs.first().unwrap());

        let object = match verb.transitivity {
            Transitivity::Intransitive => None,
            _ => Some(match self.object {
                Object::Noun => {
                    use AdjectiveOptions::{Object, Both};
                    let noun = self.nouns.choose(&mut rng).unwrap();
                    let adj = (self.adjective_options == Object || self.adjective_options == Both)
                        .then(|| self.adjectives.choose(&mut rng).unwrap());
                    noun_phrase(self.article, noun, adj)
                }
                pronoun => pronoun.to_string(),
            }),
        };
        let finish = |s: String, end: &str| match &object {
            Some(o) => format!("{s} {o}{end}"),
            None => format!("{s}{end}"),
        };


        // this case needs separatle handling because uhhh its annoying and simple enough
        if let Mood::Imperative = self.mood {
            let s = if self.negative {
                finish(format!("Don't {}", verb.base), "!")
            } else {
                finish(capitalize(&verb.base), "!")
            };
            self.sentences.push(s);
            return;
        }

        let verb_phrase = App::verb_phrase(verb, &self.subject, &self.time, &self.aspect, &self.mood, self.question || self.negative);

        let rest = &verb_phrase.rest;

        let sentence = match (self.question, self.negative) {
            (false, false) => finish(format!("{} {verb_phrase}", capitalize(&subject)), "."),
            (question, negative) => {
                let op = verb_phrase
                    .operator
                    .as_deref()
                    .expect("questions/negatives always have an operator");
                match (question, negative) {
                    (false, true) => finish(format!("{} {op} not {rest}", capitalize(&subject)), "."),
                    (true, false) => finish(format!("{} {subject} {rest}", capitalize(op)), "?"),
                    (true, true) => finish(format!("{} {subject} {rest}", capitalize(&negate_operator(op))), "?"),
                    (false, false) => unreachable!("handled by the outer match"),
                }
            }
        };
        self.sentences.push(sentence)
    }



    fn verb_phrase(v: &Verb, subject: &Subject, time: &Time, aspect: &Aspect, mood: &Mood, needs_do: bool) -> VerbPhrase {
        use {Aspect::*, Time::*, Mood::*};

        // handling 1st vs 3rd person
        let third = matches!(subject, Subject::Noun | Subject::He | Subject::She | Subject::It);
        let does = if third { "does" } else { "do" };
        let has = if third { "has" } else { "have" };
        let is = match subject {
            Subject::I => "am",
            _ if third => "is",
            _ => "are",
        };
        let was = if third || *subject == Subject::I { "was" } else { "were" };
        let present = if third { &v.third_singular } else { &v.base };

        match (mood, time, aspect) {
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

// <article> <adjective> noun. a/an is decided by the word right after it.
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

fn negate_operator(op: &str) -> String {
    match op {
        "will" => "won't".to_string(),
        "am" => "aren't".to_string(),
        _ => format!("{op}n't"),
    }
}
