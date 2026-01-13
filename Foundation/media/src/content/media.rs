#[derive(Debug)]
pub enum Media {
    Book { title: String, author: String},
    Movie { title: String, director: String},
    AudioBook {title: String},
    Podcast(u32),
    Placeholder
}

impl Media {
    pub fn desciption(&self) -> String {
        // if let Media::Book {title, author} = self {
        //     format!("Book: {} {}", title, author)
        // } else if let Media::Movie {title, director} = self {
        //     format!("Movie: {} {}", title, director)
        // } else if let Media::AudioBook {title} = self {
        //     format!("AudioBook: {}", title)
        // } else {
        //     String::from("Media Description")
        // }

        match self {
            Media::Book { title, author } => {
                format!("Book: {} {}", title, author)
            }
            Media::Movie { title, director } => {
                format!("Movie: {} {}", title, director)
            }
            Media::AudioBook { title } => {
                format!("Audiobook: {}", title)
            }
            Media::Podcast(id) => {
                format!("Podcast: {}", id)
            }
            Media::Placeholder => {
                format!("Placeholder")
            }
        }
    }
}