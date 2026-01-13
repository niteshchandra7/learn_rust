mod content;
use content::media::Media;
use content::catalog::Catalog;


// #[derive(Debug)]
// enum MightHaveAvalue<'a> {
//     ThereIsAvalue(&'a Media),
//     NoValueAvailable
// }

// fn print_media(media:Media) {
//     println!("{:#?}", media);
// }

fn main() {
    let audio_book = Media::AudioBook {
        title: String::from("An Audiobook"),
    };

    let good_movie = Media::Movie {
        title: String::from("Good Movie"),
        director: String::from("Good Director"),
    };

    let bad_book = Media::Book {
        title: String::from("Bad Book"),
        author: String::from("Bad Author"),
    };

    let podcast = Media::Podcast(2);

    let placeholder = Media::Placeholder;

    // print_media(good_movie);
    // print_media(audio_book);
    // print_media(bad_book);

    // println!("{}", audio_book.desciption());
    // println!("{}", good_movie.desciption());
    // println!("{}", bad_book.desciption());
    // println!("{}", podcast.desciption());
    // println!("{}", placeholder.desciption());


    let mut catalog = Catalog::new();
    catalog.add(audio_book);
    catalog.add(good_movie);
    catalog.add(bad_book);
    catalog.add(podcast);
    catalog.add(placeholder);

    //println!("{:#?}",catalog);
    //println!("{:#?}", catalog.items.get(0));

    // match catalog.items.get(100) {
    //     Option::Some(value) => {
    //         println!("Item: {:#?}", value);
    //     }
    //     Option::None => {
    //         println!("Nothing at that index");
    //     }
    // }

    let item = catalog.get_by_index(1);
    println!("{:#?}", item);

    // match catalog.get_by_index(3) {
    //     MightHaveAvalue::ThereIsAvalue(media) => {
    //         println!("{:#?}", media);
    //     }
    //     MightHaveAvalue::NoValueAvailable => {
    //         println!("No value exists");
    //     }
    // }
}
