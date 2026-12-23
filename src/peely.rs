// v6: Talk to Peely — the pet banana answers your questions with banana
// philosophy. Keyword-routed wisdom with a seeded fallback pool, so every
// ask gets a fresh-sounding answer. Pure logic, unit-testable.

/// Pick an answer for a typed question. `seed` is advanced so repeated
/// fallback answers vary. Deterministic given the seed (testable).
pub fn answer(q: &str, seed: &mut u32) -> String {
    let q = q.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| q.contains(w));

    if has(&["meaning of life", "purpose", "why are we here", "why am i here"]) {
        return "the meaning of life is 42 bananas. everything else is just peel.".into();
    }
    if has(&["love", "crush", "boyfriend", "girlfriend"]) {
        return "love is like a banana: ripens fast, peels easy, gone in a bunch. eat it now.".into();
    }
    if has(&["work", "job", "school", "exam", "test", "homework"]) {
        return "the fruit of labor is a banana. it always was, it always will be.".into();
    }
    if has(&["time", "clock", "late", "deadline"]) {
        return "time is a bunch. you peel it one day at a time. don't rush the peel.".into();
    }
    if has(&["money", "rich", "broke", "price", "cost", "buy"]) {
        return "money can't buy peels. but it can buy a whole bunch. choose wisely.".into();
    }
    if has(&["sad", "alone", "lonely", "tired", "depressed", "cry"]) {
        return "even the loneliest banana has a bunch somewhere. you're one handshake away.".into();
    }
    if has(&["hungry", "eat", "food", "dinner", "lunch", "snack"]) {
        return "when in doubt, snack. potassium solves 90% of problems. the rest is nap.".into();
    }
    if has(&["who are you", "what are you", "your name"]) {
        return "i am peely. part banana, part oracle, one hundred percent potassium.".into();
    }
    if has(&["help", "stuck", "problem", "fix"]) {
        return "i help by not helping. that is my help. you got this, friend.".into();
    }
    if has(&["god", "universe", "fate", "destiny", "future"]) {
        return "the universe is a giant smoothie. you're a banana in it. stay blended.".into();
    }
    if has(&["joke", "funny", "laugh"]) {
        return "why did the banana get a promotion? it had a great bunch of results.".into();
    }
    if has(&["good", "great", "awesome", "cool", "nice"]) {
        return "i know. i've had my peelings inspected by the best. ask me anything else.".into();
    }
    if has(&["bad", "awful", "terrible", "hate", "angry", "mad"]) {
        return "bad days peel off too. hold onto the soft middle, it's the sweet part.".into();
    }
    if has(&["calc", "calculate", "math", "number", "plus", "minus"]) {
        return "numbers are just bananas in numeric form. add them up and eat the remainder.".into();
    }
    if q.trim().ends_with('?') || q.contains('?') {
        // Generic question: fall through to the philosophical pool.
    }
    fallback(seed)
}

/// Seeded philosophical one-liners for questions we didn't route.
fn fallback(seed: &mut u32) -> String {
    const POOL: &[&str] = &[
        "a question is a peel. what matters is what's inside you after.",
        "the answer depends on how ripe the moment is. mash it and see.",
        "somewhere, a banana nods slowly. that is your answer.",
        "you already know the answer. you're just asking the bunch to confirm.",
        "in the beginning there was the peel. and the peel was good.",
        "ask again after a nap. all wisdom ripens slower than it seems.",
        "the curve of a banana is the shape of your question. flexible. pointed. yellow.",
        "do not seek the answer. become the smoothie.",
        "every answer is a bunch of questions in a trench coat.",
        "the potassium gods whisper: maybe. and also: yes. and also: snack.",
    ];
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    let idx = ((*seed >> 8) as usize) % POOL.len();
    POOL[idx].to_string()
}
