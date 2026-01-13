fn next_language<'a>(languages:&'a[String], target:&str) -> &'a str {
    let mut i:usize=0;
    while i<languages.len() {
        if languages[i].as_str() == target {
            i+=1;
            break;
        }
        i+=1;
    }
    if i == languages.len() {
        return "";
    }
    languages[i].as_str()
}

fn last_language(languages:&[String]) -> &str {
    languages.last().unwrap()
}

fn longest_language<'a>(lang_a:&'a str, lang_b: &'a str) -> &'a str {
    if lang_a.len() >= lang_b.len() {
        lang_a
    } else {
        lang_b
    }
}

pub fn main() {
    let languages = vec![
        String::from("rust"),
        String::from("go"),
        String::from("typescript"),
    ];

    let result = next_language(&languages, "go");
    println!("{:#?}",result);

    let last_lang = last_language(&languages);
    println!("{:#?}", last_lang);

    let long_language = longest_language("go", "rust");
    println!("{:#?}", long_language);
}