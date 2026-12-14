fn next_language<'a>(languages: &'a [String], current: &str) -> &'a str {
    let mut found = false;

    for lang in languages {
        if found {
            return lang;
        }
        
        if lang == current {
            found = true;
        }
    }

    languages.last().unwrap()
}

fn last_language<'a>(languages: &'a [String]) -> &'a str {
    languages.last().unwrap()
}

fn compare_longest<'a>(lang1: &'a str, lang2: &'a str) -> &'a str {
    if lang1.len() > lang2.len() {
        lang1
    } else {
        lang2
    }
}

fn longest_language<'a>(languages: &'a [String]) -> &'a str {
    let mut longest = &languages[0];

    for lang in languages {
        if lang.len() > longest.len() {
            longest = lang;
        }
    }

    longest
}

fn main() {
    let languages = vec![
        String::from("Rust"),
        String::from("Go"),
        String::from("TypeScript"),
        String::from("Python"),
    ];

    let result_next = next_language(&languages, "Rust");
    println!("Next language: {}", result_next);

    let result_last = last_language(&languages);
    println!("Last language: {}", result_last);

    let result_compare = compare_longest("Rust", "TypeScript");
    println!("Longest language between Rust and TypeScript: {}", result_compare);

    let result_longest = longest_language(&languages);
    println!("Longest language: {}", result_longest);
}
