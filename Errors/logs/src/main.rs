use std::fs;
use std::io::Error;

// fn divide(a:f64, b:f64) -> Result<f64, Error> {
//     if b==0.0 {
//         Result::Err(Error::other("can't divide by 0"))
//     } else {
//         Result::Ok(a/b)
//     }
// }

// fn validate_email(email:String) ->Result<(),Error> {
//     if email.contains("@") {
//         Result::Ok(())
//     } else {
//         Result::Err(Error::other("invalid email!"))
//     }
// }

// fn extract_errors(text:&str) -> Vec<&str> {
//     let split_text = text.split("\n");
//     let mut results = vec![];
//     for line in split_text {
//         if line.starts_with("ERROR") {
//             results.push(line);
//         }
//     }
//     results
// }

fn extract_errors(text:&str) -> Vec<String> {
    let split_text = text.split("\n");
    let mut results = vec![];
    for line in split_text {
        if line.starts_with("ERROR") {
            results.push(line.to_string());
        }
    }
    results
}

fn main() -> Result<(), Error> {
    //let text = fs::read_to_string("logs.txt");
    //let mut error_logs = vec![];
    // match text {
    //     Result::Ok(content) => {
    //         println!("{:#?}", content);
    //         let error_logs = extract_errors(content.as_str());
    //         match fs::write("errors.txt", error_logs.join("\n")) {
    //             Ok(..) => println!("wrote errors.txt"),
    //             Err(err) => {
    //                 println!("writing of errors.txt failed: {}", err);
    //             }
    //         }
    //     }
    //     Result::Err(error) => {
    //         print!("{:#?}",error);
    //     }
    // }

    // let text = fs::read_to_string("logs.txt").expect("failed to read logs.txt");
    // let error_logs = extract_errors(text.as_str());
    // fs::write("errors.txt", error_logs.join("\n")).expect("failed to write errors.txt");

    // Err(Error::other("went wrong"))

    let text = fs::read_to_string("logs.txt")?;
    let error_logs = extract_errors(text.as_str());
    fs::write("errors.txt", error_logs.join("\n"))?;
    Ok(())
    
    

    // let result = divide(2.4,0.0);
    // println!("{:#?}",result);
    // let result = divide(2.4,0.0);
    // match result {
    //     Result::Ok(value)  => {
    //         println!("{:#?}", value);
    //     }
    //     Result::Err(err) => {
    //         println!("{:#?}", err);
    //     }
    // }

    // match validate_email(String::from("hello@email.com")) {
    //     Result::Ok(..) => println!("email is valid!"),
    //     Result::Err(error) => println!("{:#?}",error)
    // }
}


