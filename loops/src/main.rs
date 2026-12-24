fn main() {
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
