use std::io;
// using the standard (std)::input output (io) library 
// to capture user input and output a result
// based on that input, like an equation

fn main() {
    println!("Guess the number");
    println!("Please input your guess:");
    // the statements above are 
    //print statements to the console (macro)
    let mut guess = String::new();
    //String::new is a function that
    //returns a new instance of a String (type of string that is growable, UTF-8 encoded)
    //order is type (constant=fixed (int/string/etc), mutable (int/string/etc))
    // :: is a syntax, new is an associated function that belongs to the String type
    // associated function is a function that is implemented on a type
    //new function, creates memory for a new type of String, holds space for a growable, utf-8 encoded var
    let apples = 5;
    //apples is a constant var, cannot be
    //changed, the value is fixed (=binding, constant)
    //types have instances and associated functions and mutable/constant
    //classes have methods that take in values that are specified in the function
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    //using the imported std::io library, we are calling the stdin function
    //that takes in a parameter (input in the read_line instance of that
    //class that performs many things, one is the read_line method
    // we are passing the value (that is a mutable changing value, guess)
    //whatever the user inputs the readline function is ready with the empty
    //placeholder memory space for guess
    //if we didn't import the io library with std::io, we
    //could've also used std::io::stdin().read_line(&mut guess),
    //but since we are using it in multiple places, its better to shorten it for all
    //by making the library globally accessible by importing its library
    //library->function. we pass &mut guess as an arguement, arguing that it can
    //to tell the computer what string you argue it
    //should store it in, & indicates that &mut guess is a reference to
    //a copy of the variable, and is holding space for something like that
    //but is not giving it the real thing
    //readline's job is to take in whatever the user
    //types and to append that as a utf-8 String (growable string) without
    //overwriting any of its contents so we pass a ref to it
    //like var, refs are immutable by default, so &mut is a ref
    //to the mutable var guess instead of &guess. &=reference
    //indents signify that these are various arguements a function expects
    //when read_line is called, because if it cannot read the input (it is not
    //able to be cast into a Mutable String, then expect it output
    //failure to read the guess (the return string)
    //result is an enum which is a type that can be one of multiple possible states
    //equation/function can return. We call each possible state 
    //a variant. ok is successful and error is failure. we have a fallback
    //output/state/result. err contains info about why or how the operation failed
    //via a console output or through the return string
    //values of the result type have methods defined on them, just like string has
    //that you can call. If result is an Err value, 
    //.expect will cause the program to pause and print out a message
    //to the console, like a try catch. if you don't call expect, the
    //program will compile, but you will get a warning that the value 
    //that is Result is unused, there needs to be a proper way to handle failures
    //the ref to guess is mutable and changes, but guess is always going to remain a
    //new string because it is not meant to keep the value in memory, just output the ref 
    println!("You guessed: {guess}");
    //prints the string that now contains the user's input
    //the {set} of brackets is a placeholder for whatever the user
    //prints the value of the variable. Return either becomes the cast reference
    //and then guess is the memory var that stores the input
    //empty curly brackets in this way
    //let y = 5, println!("y+2={}", y+2)
}
