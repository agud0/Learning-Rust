fn main() {

    println!("Hello World!");
    // Inline comment
    /*
        Multiline
        comment
     */

    // Cannot change
    let age = 18;

    //Can change
    let mut my_string: &str = "Hello World!";
    println!("{}",my_string);

    my_string = "Change";
    println!("{}",my_string);

    // Other type of String
    let my_string2: String = String::from("Another String");
    println!("{my_string2}");

    let mut my_int: i8 = 7;
    my_int = my_int + 5;
    println!("{}", my_int - 1);

    println!("This is the value of my_int: {}", my_int);

    let my_int64 : i64 = 10;

    let my_float : f32 = 33.33;

    //example



}
