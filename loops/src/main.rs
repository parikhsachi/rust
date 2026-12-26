fn main(){
    fahrenheit_to_celsius(32.0, 'F');
    fahrenheit_to_celsius(2.0, 'C');
    loop_practice();
    let y = fibonacci(3);
    let x = fibonacci(5);
    let z = fibonacci(10);
    println!("the results are {y} and {x} and {z}");
    christmas_carol();

}

fn loop_practice() {
    let mut count = 0;
    //can add a loop label on a loop, that ou can use break and continue 
    // to specify which loop it refers too since break/cont apply to the innermost loop
    'counting_up: loop{
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            if remaining == 9{
                break;
                //inner loop
                //counts from 10 to 9, breaks when its 9
            }
            if count == 2{
                break 'counting_up;
                //the outer loop labeled counting_up, counts from 0 to 2
            }
            remaining -= 1;
        }
        count += 1;
    }

    println!("end cnt: {count}");

    //while loops, while the cond is true, loop runs, when it isn't true, the program calls break
    //you can implement this w if/loop/else and break but its easier to use while

    let mut number = 3;

    while number > 0 {
        println!("number = {number}");
        number -= 1;
    }
    //can also use while to loop over a collection such as an array
    //error prone bc if the array changes definition but the condition was not updated, the code
    //would panic if the index isn't valid, slow as well since the compiler adds runtime for each conditional check

    let a: [i32;5] = [5,4,3,2,1];
    for element in a {
        println!("the value is at {element}");
    
    }
    //for loops are safer and more efficient than while loops for iterating over collections
    


}

// ch 3 exercises
//You made it! This was a sizable chapter: you learned about variables, scalar and compound
//data types, functions, comments, if expressions, and loops! To practice with the concepts
//discussed in this chapter, try building programs to do the following:
//• Convert temperatures between Fahrenheit and Celsius.

//32 F -> 0C; C = (F - 32) / 1.8.

fn fahrenheit_to_celsius(degrees:f32, suffix:char) {
    let result: f32;
    if suffix == 'C' || suffix == 'c'{
        result = 1.8*degrees + 32.0;
        println!("The converted temperature is {result} F degrees");
    } else {
        result = (degrees-32.0)*1.8;
        println!("The converted temperature is {result} C degrees");
    }
}


//• Generate the nth Fibonacci number.
// base case: n = 0 -> 0
// n = 1 -> 1
// n = 2 -> 1+1 or n-1 + n, which is
//general equation is  n + prevsum


fn fibonacci(n:i32)->i32 {
    if n <= 0{
        return 0
    } else if n == 1 {
        return 1
    }
    return fibonacci(n-1) + fibonacci(n-2)
}
//• Print the lyrics to the Christmas carol “The Twelve Days of Christmas,” taking advantage
//of the repetition in the song.

fn christmas_carol(){
    let presents = ["partridge in a pear tree", "two turtle doves", "three french hens", "four calling birds", "five golden rings",
    "six geese a-laying", "seven swans a-swimming", "eight maids a-milking", "nine ladies dancing", "ten lords a leaping", "eleven pipers piping",
    "twelve drummers drumming"];
    for day in 1..12{
        println!("On the {day}");
        if day == 1 {
            println!("st");
        } else if day == 2 {
            println!("nd");
        } else if day == 3 {
            println!("rd")
        } else {
            println!("th")
        }
        let present = presents[day-1];
        println!("day of Christmas, my true love gave to me {present}.");
    }
}

//When you’re ready to move on, we’ll talk about a concept in Rust that doesn’t commonly exist
//in other programming languages: ownership.


