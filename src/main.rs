use std::io;
use std::fs;
use std::fs::File;
use std::io::Write;

struct Card {
    name: String,
    set: String,
    quantity: u32,                        // unsigned 32 bit integer (no negative number)
    value: f64,                           // floating point 64 bit, capable of storing large values and decimal places
}

fn display_collection(collection: &Vec<Card>) {                             //display fn takes in a collection and displays it to user
    if collection.is_empty(){                                               //check if collection is empty
        println!("Collection is empty, nothing to display");
    }

    for card in collection {                                                //loop through every card in the collection
    println!("Card Name: {}", card.name);                                   //print card name
    println!("Set: {}", card.set);                                          //print card set
    println!("Quantity: {}", card.quantity);                                //print card quantity
    println!("Value: ${:.2}", card.value);                                  //print card value
    println!(" ");                                                          //print space for readability
    }
}

fn save_collection(collection: &Vec<Card>) {                                      //save fn that takes in a collection and saves it to a system
    let mut file = File::create("collection.txt").expect("Failed to create file"); //create a file using the create function from the 
                                                                                    //std::fs::File module, expect if failed to create 
    for card in collection {                                                //for loop to save every card currently in the collection
        writeln!(file, "{},{},{},{:.2}",                                    //writeln! macro writes all fields to a file separated by commas
            card.name,                                                      //write the card name to the file
            card.set,                                                       //write the card set to the file
            card.quantity,                                                  //write the quantity to the file
            card.value                                                      //write the value to the file
        ).expect("Failed to write to file");                                //panic if failed to write to file
    }

    println!("Collection saved!");                                          //prompt upon success
}

fn load_collection(collection: &mut Vec<Card>) {                        //fn to load a saved collection
    let contents = match fs::read_to_string("collection.txt") {         //content variable loads everything from the "collection.txt" file
       Ok(data) => data,                                                //makes sure contents were loaded properly                                               
        Err(_) => {                                                     //else catch error and returns
            println!("Could not load collection.");
            return;
        }
    };   

    collection.clear();                                                 //clears the current contents of collection before loading

   for line in contents.lines() {                                       //loop through each line from the file
        let parts: Vec<&str> = line.split(',').collect();               //parts variable to collect each different part of the card Vec 
                                                                        //separated by commas.          
        if parts.len() == 4 {                                           //if we we have 4 parts, we can create the card
            let card = Card {                                           //card = Card structure
                name: parts[0].to_string(),                             //parts[0] accesses the name that was collected and creates a string
                set: parts[1].to_string(),                              //parts[1] accesses the set name and creates a string
                quantity: parts[2].parse().unwrap_or(0),                //parts[2] accesses the quantity and parses it to an integer
                value: parts[3].parse().unwrap_or(0.0),                 //parts[3] accesses the value and parses it to an f64
            };
            collection.push(card);                                      //push adds the card to the collection
        }
    }

    println!("Collection Loaded!");                                     //prints if collection was loaded successfully
}

fn add_card(collection: &mut Vec<Card>) {
    let mut name = String::new();                                           //mutable variable for name
    let mut set = String::new();                                            //mutable variable for set
    let mut quantity = String::new();                                       //mutable variable for quantity
    let mut value = String::new();                                          //mutable variable for value

    loop {                                                                  //use loop to prevent user from leaving name empty
        name.clear();                                                       //clear any previous invalid input

        println!("Enter card name:");                                       //prompt user
        io::stdin().read_line(&mut name).expect("failed to read name");     //read the name otherwise throw error
        if name.trim().is_empty() {                                         //check if name is empty
            println!("Please enter a name");
        }
        else {                          
            break;                                                          //move on to next prompt
        }
    }

    loop {
        set.clear();                                                        //clear any previous invalid input

        println!("Enter card set:");                                        //prompt user
        io::stdin().read_line(&mut set).expect("failed to read set");       //read the set otherwise throw error
        if set.trim().is_empty() {                                          //check if user left the set empty
            println!("Please enter a set");
        }
        else {
            break;                                                          //move on to next prompt
        }
    }

    println!("Enter card quantity:");                                       //prompt user
    io::stdin().read_line(&mut quantity).expect("failed to read quantity"); //read the quantity otherwise throw error

    println!("Enter card value:");                                          //prompt user
    io::stdin().read_line(&mut value).expect("failed to read value");       //read the value otherwise throw error

    let quantity: u32 = match quantity.trim().parse() {                     //trim quantity and parse into an integer
        Ok(num) => num,                                                     //check for valid number
        Err(_) => {                                                         //throw error if invalid quantity
            println!("invalid quantity");
            return;
        }
    };

    let value: f64 = match value.trim().parse::<f64>() {                    //trim value and parse it to a f64
        Ok(num) if num.is_finite() && num >= 0.0 => num,                    //check for valid value
        _ => {                                                              //throw error otherwise
            println!("invalid value");                                          
            return;
        }
    };
    let card = Card {                                                       //create card structure for the newly added card
        name: name.trim().to_string(),                                      //assign contents to the structure
        set: set.trim().to_string(),
        quantity: quantity,
        value: value,
    };

    collection.push(card);                                                  //push it into the collection

    println!("Card added successfully");    
}

fn remove_card(collection: &mut Vec<Card>) {                                    //remove function that removes card(s) from a collection
    if collection.is_empty() {                                                  //empty check
        println!("The collection is empty, nothing to remove");
        return;
    }

    for (index, card) in collection.iter().enumerate() {                        //for loop to create prompt for user input before removal,
        println!("{}. {} - {}", index + 1, card.name, card.set);                //starts at 1. instead of 0.
    }
    
    loop {
        let mut user_input = String::new();                                     //loop to ensure valid input
        println!("Enter the number of the card you want removed or press 0 to cancel your request:" );  
        io::stdin().read_line(&mut user_input).expect("failed to read input");                //read in user input or throw expect error

        let choice: usize = match user_input.trim().parse() {                //create choice variable from user input that is an unsigned int
            Ok(num) => num,                                                  //make sure the conversion worked
            Err(_) => {                                                      //error catch otherwise
                println!("invalid input");                                      
                continue;                                                    //continue and prompt again
            }
        };
    
        if choice > 0 && choice <=collection.len() {                      //check for valid choice within range
            collection.remove(choice - 1);                                //remove card at the chosen choice -1 since started at [1] instead of [0]
            println!("Card removed successfully");                        //prompt upon success
            break;
        }
        else if choice == 0 {                                            //cancel removal if 0
            println!("Cancelling your request");
            return;                                                     //return to main menu
        }
        else {
            println!("Not a valid card number");                        //prompt user and loop again 
        }
    }
}

 fn total_value_of_collection(collection: &Vec<Card>) -> f64 {                              //fn to calculate total value of collection, returns f64
    let mut total_value: f64 = 0.0;                                                         //mutable variable to hold the total value

    if collection.is_empty() {                                                              //check if collection is empty
        println!("The collection is empty, add cards to your collection to get started!");
    }

    for card in collection {                                                             //otherwise loop through collection 
        total_value += card.value * card.quantity as f64;                                //check each cards value and multiply it by the quantity
    }                                                                                    //and increase the total_value variable ensuring its an f64

    return total_value;                                                                 //return total_value to the main fn
}

fn main (){
    let mut collection: Vec<Card> = Vec::new();                                        //creates a Collection Vec
    
    loop {
        println!("-------------------Welcome to CollectingRust !-----------------");   //Interactive Menu prompt for user
        println!("Choose a menu option and press enter");
        println!("1. Load a collection");
        println!("2. Display Collection");
        println!("3. Add a card to your collection");
        println!("4. Remove a card from your collection");
        println!("5. Calculate value of collection");
        println!("6. Save a collection");
        println!("7. Exit");
    
    
        let mut user_input = String::new();                                         //variable for storing user input
        io::stdin().read_line(&mut user_input).expect("failed to read line");       //read in user input otherwise throw expect error

        let menu_option: u32 = match user_input.trim().parse() {                    //parse userinput into an integer removing newline character
            Ok(num) => num,                                                         //make sure userinput was parsed into an int
            Err(_) => {                                                             //error catch otherwise
                println!("Please enter a valid number.");
                continue;                                                           //allow user to keep entering until valid
            }
        };
        
        match menu_option {                                                         //matches user input to a menu option if parsed properly
        1 => load_collection(&mut collection),                                      //calls load collection function
        2 => display_collection(&collection),                                       //calls display collection function
        3 => add_card(&mut collection),                                             //calls the add_card function
        4 => remove_card(&mut collection),                                          //calls the remove card function
        5 => println!("Total Value: ${:.2}" , total_value_of_collection(&collection)),      //calls the total value function
        6 => save_collection(&collection),                                          //calls the save function
        7 => {
            println!("Exiting... ");                                                //allows user to exit
            break;
        },
        _ => println!("invalid menu choice"),                                       //prompts user to enter a valid menu option
        }
    }
}