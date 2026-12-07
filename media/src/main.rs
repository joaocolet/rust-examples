mod content;

use content::media::Media;
use content::catalog::Catalog;

fn main() {
    let audiobook = Media::Audiobook { title: String::from("An Audiobook") };
    let good_movie = Media::Movie { title: String::from("A Good Movie"), director: String::from("A Good Director") };
    let bad_book = Media::Book { title: String::from("A Bad Book"), author: String::from("A Bad Author") };
    let podcast = Media::Podcast(10);
    let placeholder = Media::Placeholder;

    println!("{}", audiobook.description());

    let mut catalog = Catalog::new();

    catalog.add_item(audiobook);
    catalog.add_item(good_movie);
    catalog.add_item(bad_book);
    catalog.add_item(podcast);
    catalog.add_item(placeholder);

    let item = catalog.get_by_index(0);
    println!("{:#?}", item);
    //let placeholder = Media::Placeholder;
    //println!("{:#?}", item.unwrap_or(&placeholder));
}
