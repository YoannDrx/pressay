//! Confidence-gated text-based language identification.
//!
//! Last-resort evidence for filler-word removal when neither the user's
//! language selection nor the transcription model identifies the output
//! language. Detection is constrained to the languages the active model can
//! produce and fails closed: any doubt returns `None`, which callers treat as
//! an unknown output language.

use whatlang::{Detector, Lang};

/// Minimum whatlang confidence (0.0–1.0) to accept a detection, on top of
/// whatlang's own `is_reliable()` heuristic. A wrong accepted language can
/// reintroduce real-word deletion (e.g. Portuguese "um"), so the gate is
/// deliberately strict: calibrated on ~8k short Tatoeba sentences across the
/// 16 filler-profile languages, `is_reliable() && confidence >= 0.9` fires on
/// ~66% of sentences with 99.9% accuracy (script-distinct languages ~100%,
/// Latin-script languages 22–64%). Missed detections merely skip gated filler
/// removal; the universal tier still applies.
const MIN_CONFIDENCE: f64 = 0.9;

/// Converts a model language code to whatlang's ISO 639-3 enum.
///
/// Model metadata may use ISO 639-1, ISO 639-3, or BCP-47-style regional and
/// script tags. Filler profiles only care about the primary language, so
/// `pt-BR`/`PT_br` normalize to `pt` and `zh-Hant` normalizes to `zh`.
/// Whatlang represents Mandarin as `cmn`, which has no ISO 639-1 form.
fn whatlang_lang_for_model_code(code: &str) -> Option<Lang> {
    let primary = code
        .trim()
        .split(&['-', '_'][..])
        .next()?
        .to_ascii_lowercase();

    if primary == "zh" {
        return Some(Lang::Cmn);
    }

    let language = match primary.len() {
        2 => isolang::Language::from_639_1(&primary)?,
        3 => isolang::Language::from_639_3(&primary)?,
        _ => return None,
    };

    Lang::from_code(language.to_639_3())
}

fn iso639_1_for_whatlang(lang: Lang) -> Option<&'static str> {
    match lang {
        Lang::Cmn => Some("zh"),
        other => isolang::Language::from_639_3(other.code())?.to_639_1(),
    }
}

/// Detects the language of transcribed text, constrained to the languages the
/// model can output. Returns an ISO 639-1 code only for a reliable,
/// high-confidence detection; `None` otherwise.
pub fn detect_output_language(text: &str, supported_languages: &[String]) -> Option<String> {
    // Codes whatlang cannot represent (e.g. Maltese in Parakeet V3's list,
    // Cantonese in SenseVoice's) are dropped rather than disabling detection
    // for the whole model. Text in a dropped language only causes harm if it
    // clears the confidence gate as en/de/fr — the only gated filler profiles —
    // which is the same misdetection risk the gate already absorbs for in-list
    // confusions like pt vs es.
    let allowlist: Vec<Lang> = supported_languages
        .iter()
        .filter_map(|code| whatlang_lang_for_model_code(code))
        .collect();

    let detector = if supported_languages.is_empty() {
        // No published metadata means no constraint, not no detection.
        Detector::new()
    } else if allowlist.is_empty() {
        // Metadata exists but none of it is representable: any detection
        // would name a language the model cannot output.
        return None;
    } else {
        Detector::with_allowlist(allowlist)
    };
    let info = detector.detect(text)?;
    if !info.is_reliable() || info.confidence() < MIN_CONFIDENCE {
        return None;
    }

    iso639_1_for_whatlang(info.lang()).map(str::to_string)
}

/// Minimum whatlang confidence for the dictation language guard. Lower than
/// [`MIN_CONFIDENCE`] on purpose: a false alarm only costs one re-transcription
/// in the language the user chose, while a miss pastes the wrong language.
const LANGUAGE_GUARD_MIN_CONFIDENCE: f64 = 0.5;

/// A language switch is reported when clauses read as English hold at least
/// this share (1/N) of the dictation's words: Parakeet V3 sometimes switches
/// to English halfway through a French sentence and keeps going.
const ENGLISH_CLAUSE_SHARE_DENOMINATOR: usize = 3;

/// Shortest clause judged by statistical detection alone: below this, whatlang
/// is guessing.
const CLAUSE_MIN_WORDS_FOR_DETECTION: usize = 4;

/// English words that French never uses as words. Shared spellings ("a", "an",
/// "on", "or", "me", "ok", "super", "message", "but", "call"…) are left out on
/// purpose: French uses them too.
const ENGLISH_ONLY_WORDS: &[&str] = &[
    "i",
    "you",
    "we",
    "they",
    "he",
    "she",
    "it",
    "its",
    "it's",
    "i'm",
    "i've",
    "i'll",
    "i'd",
    "you're",
    "you've",
    "we're",
    "they're",
    "isn't",
    "aren't",
    "wasn't",
    "doesn't",
    "didn't",
    "don't",
    "can't",
    "won't",
    "there's",
    "the",
    "of",
    "to",
    "in",
    "at",
    "so",
    "much",
    "and",
    "not",
    "is",
    "are",
    "was",
    "were",
    "be",
    "been",
    "being",
    "okay",
    "off",
    "out",
    "into",
    "my",
    "your",
    "our",
    "their",
    "his",
    "him",
    "them",
    "what",
    "which",
    "this",
    "that",
    "these",
    "those",
    "with",
    "for",
    "can",
    "could",
    "will",
    "would",
    "should",
    "have",
    "has",
    "had",
    "do",
    "does",
    "did",
    "later",
    "thank",
    "thanks",
    "please",
    "yes",
    "see",
    "there",
    "where",
    "here",
    "one",
    "just",
    "very",
    "really",
    "also",
    "than",
    "then",
    "from",
    "about",
    "if",
    "when",
    "how",
    "why",
    "who",
    "all",
    "some",
    "something",
    "sometimes",
    "anything",
    "nothing",
    "everything",
    "get",
    "got",
    "going",
    "make",
    "made",
    "know",
    "think",
    "want",
    "need",
    "until",
    "because",
    "example",
    "send",
    "back",
    "tomorrow",
    "today",
    "good",
    "night",
    "morning",
    "kiss",
    "by",
];

/// French function words, a few greetings, and elided forms (`c'`, `j'`…).
const FRENCH_WORDS: &[&str] = &[
    "je", "j", "tu", "il", "elle", "nous", "vous", "ils", "elles", "le", "la", "les", "l", "un",
    "une", "des", "du", "de", "d", "et", "est", "c", "ce", "cet", "cette", "ces", "ça", "qui",
    "que", "qu", "quoi", "pas", "ne", "n", "oui", "non", "merci", "au", "aux", "pour", "avec",
    "sur", "sous", "dans", "chez", "sans", "vers", "entre", "mais", "ou", "où", "donc", "comme",
    "quand", "comment", "pourquoi", "combien", "parce", "aussi", "encore", "puis", "si", "très",
    "bien", "bonne", "bon", "bonjour", "bonsoir", "salut", "demain", "accord", "alors", "voilà",
    "te", "t", "moi", "toi", "lui", "eux", "mon", "ma", "mes", "ton", "ta", "tes", "son", "sa",
    "ses", "notre", "votre", "nos", "vos", "leur", "leurs", "se", "s", "y", "en", "tout", "toute",
    "tous", "rien", "plus", "peux", "peut", "veux", "faut", "fait", "faire", "fais", "vais", "va",
    "voir", "dit", "fois", "suis", "es", "sont", "ai", "as", "avons",
];

/// Counts English-only and French words in `text`. A word written with a
/// French diacritic counts as French.
fn english_and_french_hits(text: &str) -> (usize, usize) {
    let mut english = 0;
    let mut french = 0;
    let lowered = text.to_lowercase();
    for word in words(&lowered) {
        if ENGLISH_ONLY_WORDS.contains(&word) {
            english += 1;
            continue;
        }
        if word.chars().any(|c| "àâçéèêëîïôûùüÿœæ".contains(c)) {
            french += 1;
            continue;
        }
        // "c'est" → "c" + "est"; "aujourd'hui" stays one unknown word.
        let parts: Vec<&str> = word.split(['\'', '’']).collect();
        let elided = parts.len() > 1;
        // A lone letter ("S not A") is French only when elided ("s'il").
        if parts
            .iter()
            .any(|part| FRENCH_WORDS.contains(part) && (elided || part.chars().count() > 1))
        {
            french += 1;
        }
    }
    (english, french)
}

/// Words of `text`: runs of letters, apostrophes kept inside ("c'est").
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '’'))
        .map(|raw| raw.trim_matches(|c| c == '\'' || c == '’'))
        .filter(|word| !word.is_empty())
}

/// What the language guard measured in one dictation. Counts only, never
/// text, so it can be logged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageSwitchEvidence {
    /// Words in the dictation.
    pub words: usize,
    /// English-only words (French expectations only, otherwise 0).
    pub english_words: usize,
    /// French words (French expectations only, otherwise 0).
    pub expected_words: usize,
    /// Words in clauses that read as English.
    pub english_clause_words: usize,
    /// Whether the dictation, or a large part of it, came out in English.
    pub switched: bool,
}

/// Whether a clause of a dictation in `expected` reads as English.
fn clause_reads_as_english(clause: &str, expected: Lang, detector: &Detector) -> bool {
    if expected == Lang::Fra {
        // Word evidence first: "I've made a screenshot" has no French word.
        let (english, french) = english_and_french_hits(clause);
        if english > french && english >= 2 {
            return true;
        }
        if french > 0 || english > 0 {
            return false;
        }
    }
    words(clause).count() >= CLAUSE_MIN_WORDS_FOR_DETECTION
        && detector.detect(clause).is_some_and(|info| {
            info.lang() == Lang::Eng && info.confidence() >= LANGUAGE_GUARD_MIN_CONFIDENCE
        })
}

/// Measures how much of `text` came out in English when the user dictates in
/// `expected`. `None` for English, unmappable or empty expectations, and for
/// text with no letters.
///
/// Parakeet V3 ignores language hints and picks the language itself. It
/// sometimes answers wholly in English ("Okay, so much." for "Ok, ça
/// marche."), and sometimes switches halfway ("Pour envoyer le rapport,
/// j'aimerais que le bouton soit visible, until I've finished my review, you
/// know."). A switch is reported when:
/// - for French, English-only words outnumber French ones, which works on two-
///   or three-word phrases where statistical detection cannot;
/// - clauses reading as English hold a third of the words or more;
/// - a whatlang detection limited to the expected language and English says
///   English (used for French only when no French word was found).
pub fn language_switch_evidence(text: &str, expected: &str) -> Option<LanguageSwitchEvidence> {
    let expected_lang = whatlang_lang_for_model_code(expected)?;
    if expected_lang == Lang::Eng || !text.chars().any(char::is_alphabetic) {
        return None;
    }
    let detector = Detector::with_allowlist(vec![expected_lang, Lang::Eng]);
    let lowered = text.to_lowercase();
    let total_words = words(&lowered).count();
    let english_clause_words = text
        .split(|c: char| ".,;:!?…\n".contains(c))
        .filter(|clause| clause_reads_as_english(clause, expected_lang, &detector))
        .map(|clause| words(clause).count())
        .sum::<usize>();
    let (english_words, expected_words) = if expected_lang == Lang::Fra {
        english_and_french_hits(text)
    } else {
        (0, 0)
    };

    let mostly_english_words = expected_lang == Lang::Fra && english_words > expected_words;
    let english_clauses = english_clause_words > 0
        && english_clause_words * ENGLISH_CLAUSE_SHARE_DENOMINATOR >= total_words;
    let detected_english = (expected_lang != Lang::Fra || expected_words == 0)
        && detector.detect(text).is_some_and(|info| {
            info.lang() == Lang::Eng && info.confidence() >= LANGUAGE_GUARD_MIN_CONFIDENCE
        });

    Some(LanguageSwitchEvidence {
        words: total_words,
        english_words,
        expected_words,
        english_clause_words,
        switched: mostly_english_words || english_clauses || detected_english,
    })
}

/// Whether `text`, or a large part of it, reads as English when the user
/// dictates in `expected`. See [`language_switch_evidence`].
pub fn reads_as_english_instead_of(text: &str, expected: &str) -> bool {
    language_switch_evidence(text, expected).is_some_and(|evidence| evidence.switched)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn langs(codes: &[&str]) -> Vec<String> {
        codes.iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn detects_portuguese_sentence_containing_um() {
        let detected = detect_output_language(
            "eu vi um carro na rua ontem de manhã quando fui ao mercado",
            &langs(&["en", "pt", "es"]),
        );
        assert_eq!(detected.as_deref(), Some("pt"));
    }

    #[test]
    fn short_ambiguous_text_returns_none() {
        let detected = detect_output_language("um ok", &langs(&["en", "pt"]));
        assert_eq!(detected, None);
    }

    #[test]
    fn normalizes_model_language_codes() {
        assert_eq!(whatlang_lang_for_model_code("pt-BR"), Some(Lang::Por));
        assert_eq!(whatlang_lang_for_model_code("PT_br"), Some(Lang::Por));
        assert_eq!(whatlang_lang_for_model_code("eng"), Some(Lang::Eng));
        assert_eq!(whatlang_lang_for_model_code("zh-Hant"), Some(Lang::Cmn));
        assert_eq!(iso639_1_for_whatlang(Lang::Cmn), Some("zh"));
    }

    #[test]
    fn regional_allowlist_preserves_portuguese_detection() {
        let detected = detect_output_language(
            "eu vi um carro na rua ontem de manhã quando fui ao mercado",
            &langs(&["en", "pt-BR"]),
        );
        assert_eq!(detected.as_deref(), Some("pt"));
    }

    #[test]
    fn unmappable_codes_are_dropped_not_fatal() {
        // SenseVoice lists Cantonese (`yue`), which whatlang cannot represent;
        // detection must still work for the representable languages.
        let detected = detect_output_language(
            "um so the weather forecast said it would probably rain throughout the whole weekend",
            &langs(&["zh", "yue", "en", "ja", "ko"]),
        );
        assert_eq!(detected.as_deref(), Some("en"));
    }

    #[test]
    fn parakeet_v3_language_list_still_detects() {
        // Parakeet V3's metadata includes Maltese (`mt`), unrepresentable in
        // whatlang; the remaining 24 languages must stay detectable.
        let parakeet_v3 = langs(&[
            "bg", "hr", "cs", "da", "nl", "en", "et", "fi", "fr", "de", "el", "hu", "it", "lv",
            "lt", "mt", "pl", "pt", "ro", "sk", "sl", "es", "sv", "ru", "uk",
        ]);
        let detected = detect_output_language(
            "eu vi um carro na rua ontem de manhã quando fui ao mercado",
            &parakeet_v3,
        );
        assert_eq!(detected.as_deref(), Some("pt"));
    }

    #[test]
    fn fully_unmappable_metadata_fails_closed() {
        // If nothing the model outputs is representable, any answer would name
        // a language the model cannot produce.
        let text = "eu vi um carro na rua ontem de manhã quando fui ao mercado";
        assert_eq!(detect_output_language(text, &langs(&["yue"])), None);
    }

    #[test]
    fn missing_metadata_detects_unconstrained() {
        let detected = detect_output_language(
            "eu vi um carro na rua ontem de manhã quando fui ao mercado",
            &[],
        );
        assert_eq!(detected.as_deref(), Some("pt"));
    }

    #[test]
    fn english_output_contradicts_a_french_dictation() {
        for text in [
            "Thank you very much for your help.",
            "I will send you the file tomorrow morning.",
            "Can you call me back when you get this message?",
            // Parakeet V3 outputs for short French clips (macOS voices).
            "Okay, so much.",
            "I could kiss off it.",
            "Ooh, we missy.",
            "Dacod, cast off it.",
            "And one later main.",
            "S not A.",
        ] {
            assert!(reads_as_english_instead_of(text, "fr"), "{text}");
        }
    }

    #[test]
    fn french_output_matches_a_french_dictation() {
        for text in [
            "Merci beaucoup pour ton aide.",
            "Je t'envoie le fichier demain matin.",
            "Est-ce que tu peux me rappeler quand tu as ce message ?",
            "On se voit à quelle heure ?",
            "Oui, merci.",
            "Ok, ça marche.",
            "C'est noté.",
            "Je te rappelle.",
            "Super, à tout à l'heure.",
            "It's ok pour moi, on fait le meeting demain.",
            "Je vais checker le call avec Thomas.",
        ] {
            assert!(!reads_as_english_instead_of(text, "fr"), "{text}");
        }
    }

    #[test]
    fn a_switch_to_english_halfway_through_is_caught() {
        // Shapes of real Parakeet V3 outputs for French dictations: French at
        // first, then English for the rest of the utterance.
        for text in [
            "Pour envoyer le rapport, j'aimerais bien que le bouton soit visible in the corner of the page, until I've finished my review, I've made a screenshot, you know.",
            "Parfois c'est très utile that the coach is in vacancy, for example the sessions where he has planned his week, you know. Don't know that.",
            "J'ai appelé le service client. I did that it wanted the case, and that there was one box at the counter.",
            "Je voulais te dire que la réunion est décalée, because the client is not available until Thursday and we need more time.",
        ] {
            let evidence = language_switch_evidence(text, "fr").unwrap();
            assert!(evidence.switched, "{evidence:?} {text}");
        }
    }

    #[test]
    fn french_with_anglicisms_or_a_short_quote_is_left_alone() {
        for text in [
            "Est-ce que tu peux merger la PR quand la CI est verte ?",
            "Je vais checker le build et je te fais un retour, c'est ok pour moi.",
            "Pour la landing, j'aimerais quelque chose de très immersif avec beaucoup d'animation au scroll et de la 3D.",
            "On fait un point sur le reporting demain matin, see you.",
            "Le déploiement sur Vercel a échoué, tu peux relancer le workflow s'il te plaît ?",
            "Je reviens dans un an, or je ne sais pas encore où je serai.",
            "Il m'a dit thank you et il est parti, donc je pense que c'est réglé pour cette fois.",
            "Bonjour Thomas, je reviens vers toi concernant le devis que tu m'as envoyé la semaine dernière, est-ce qu'on peut en parler demain matin ?",
        ] {
            let evidence = language_switch_evidence(text, "fr").unwrap();
            assert!(!evidence.switched, "{evidence:?} {text}");
        }
    }

    #[test]
    fn english_clauses_are_caught_in_other_languages() {
        assert!(reads_as_english_instead_of(
            "Ich wollte dir sagen, dass das Treffen verschoben ist, because the client is not available until Thursday and we need more time to prepare.",
            "de"
        ));
        assert!(!reads_as_english_instead_of(
            "Ich wollte dir sagen, dass das Treffen verschoben ist, weil der Kunde erst am Donnerstag Zeit hat.",
            "de"
        ));
    }

    #[test]
    fn language_guard_ignores_english_expectations_and_empty_text() {
        assert!(!reads_as_english_instead_of("Thank you very much.", "en"));
        assert!(!reads_as_english_instead_of(
            "Thank you very much.",
            "en-US"
        ));
        assert!(!reads_as_english_instead_of("", "fr"));
        assert!(!reads_as_english_instead_of("...", "fr"));
        assert!(!reads_as_english_instead_of("Thank you very much.", "auto"));
    }

    #[test]
    fn language_guard_accepts_regional_codes() {
        assert!(reads_as_english_instead_of(
            "I will send you the file tomorrow morning.",
            "fr-CA"
        ));
        assert!(reads_as_english_instead_of(
            "I will send you the file tomorrow morning.",
            "de"
        ));
    }
}
