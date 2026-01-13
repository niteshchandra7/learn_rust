struct Colors {
    colors: Vec<String>
}

impl Colors {
    pub fn new(colors:Vec<String>) -> Colors {
        Colors {
            colors
        }
    }

    pub fn print_elements(&self) {
        self.print_elements_using_while();
        self.print_elements_using_for();
        self.print_elements_using_for_each();
        self.print_elements_using_map();
    }

    pub fn print_elements_using_for(&self) {
        println!("print elements using for...");
        for color in self.colors.clone() {
            println!("{:#?}", color);
        }
    }

    pub fn print_elements_using_for_each(&self) {
        println!("print elements using for_each...");
        let colors_list:&Vec<String> = &self.colors;
        colors_list.iter().for_each(|el| println!("{:#?}", el));
    }

    pub fn print_elements_using_while(&self){
        println!("print elements using while...");
        let mut colors_iter = self.colors.iter();
        let mut output:Option<&String> = colors_iter.next();
        while output != None {
            println!("{:#?}", output.unwrap());
            output = colors_iter.next();
        }
    }

    pub fn print_elements_using_map(&self) {
        println!("print elements using for_each and map...");
        let colors_list:&[String] = &self.colors;
        colors_list.iter().map(|el| format!("{} {}", el, el)).for_each(|el| println!("{:#?}", el));
    }

    pub fn shorten_strings_using_for_each(&mut self) {
        println!("shorten strings using for each...");
        self.colors.iter_mut().for_each(|el|el.truncate(1));
        self.print_elements();
    }

    pub fn shorten_strings(&mut self){
        self.shorten_strings_using_for_each();
        self.shorten_strings_using_for();
    }

    pub fn shorten_strings_using_for(&mut self) {
        println!("shorten strings using for...");
        for color in &mut self.colors {
            color.truncate(1);
        }
        self.print_elements();
    }

    pub fn to_uppercase_using_for(&self) -> Vec<String> {
        let mut updated_colors:Vec<String> = vec![];
        for color in &self.colors {
            updated_colors.push(color.to_uppercase());
        }
        println!("{:#?}", updated_colors);
        return updated_colors;
    }

    pub fn to_uppercase(&self){
        self.to_uppercase_using_collect();
        self.to_uppercase_using_for();
    }

    pub fn to_uppercase_using_collect(&self) -> Vec<String> {
        let updated_colors = self.colors.iter().map(|el| el.to_uppercase()).collect::<Vec<String>>();
        println!("{:#?}",updated_colors);
        return updated_colors;
    }

    pub fn move_elements(colors:Vec<String>) -> Vec<String> {
        let mut result = vec![];
        colors.into_iter().for_each(|el|result.push(el));
        return result;
    }

    pub fn explode(&self) -> Vec<Vec<String>> {
        let elements = &self.colors;
        elements.
        iter().
        map(|el|el.chars().map(|c|c.to_string()).collect::<Vec<String>>()).
        collect::<Vec<Vec<String>>>()
    }

    pub fn find_color_or(elements:&[String], search:&str, fallback:&str) -> String {
        elements.iter().find(|el|el.contains(search)).map_or(String::from(fallback), |el|el.to_string())
    }


}


fn main() {
    let value: Vec<String> = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue"),
    ];

    let mut colors = Colors::new(value);
    let found = Colors::find_color_or(&colors.colors, "re", "orange");
    println!("{:#?}",found);
    let result = colors.explode();
    println!("exploded vector: {:#?}", result);
    colors.print_elements();
    colors.to_uppercase();
    colors.shorten_strings();
    let destination = Colors::move_elements(colors.colors);
    println!("{:#?}", destination);
    

}
