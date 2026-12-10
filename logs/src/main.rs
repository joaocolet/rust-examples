use std::fs;
use std::io::Error;

/*
fn divide(a: f64, b: f64) -> Result<f64, Error> {
    if b == 0.0 {
        Err(Error::other("Cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

fn validate_email(email: String) -> Result<(), Error> {
    if email.contains("@") {
        Ok(())
    } else {
        Err(Error::other("Invalid email address, must have and @ symbol"))
    }
}
*/

fn extract_errors(text: &str) -> Vec<String> {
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
    /*match divide(5.0, 2.0){
        Ok(result_of_division) => {
            println!("{}", result_of_division);
        }
        Err(what_went_wrong) => {
            println!("{}", what_went_wrong);
        }
    }
    
    match validate_email(String::from("abc@def.com")){
        Ok(..) => {
            println!("Valid email address");
        }
        Err(what_went_wrong) => {
            println!("{}", what_went_wrong);
        }
    }*/

    /*match fs::read_to_string("logs.txt") {
        Ok(text_that_was_read) => {
            let error_logs = extract_errors(&text_that_was_read);
            match fs::write("errors.txt", error_logs.join("\n")) {
                Ok(..) => {
                    println!("Error logs written to errors.txt");
                }
                Err(reason_write_fail) => {
                    println!("{}", reason_write_fail);
                }
            }
        }
        Err(what_went_wrong) => {
            println!("{}", what_went_wrong);
        }
    }*/

    /*let text = fs::read_to_string("logs.txt").expect("Failed to read logs.txt");
    let error_logs = extract_errors(&text);
    fs::write("errors.txt", error_logs.join("\n")).expect("Failed to write errors.txt");*/

    let text = fs::read_to_string("logs.txt")?;
    let error_logs = extract_errors(&text);
    fs::write("errors.txt", error_logs.join("\n"))?;

    Ok(())
}
