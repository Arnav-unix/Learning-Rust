fn main() {
    // ////////////////// Arrays
    //
    // Structure:
    // let variable: [type; size] = [val1, val2, val3...]
    //
    // note: the actual size must match the written size,
    // all of the types must also match the written type.

    // number array example
    let x: [i32; 5] = [138, 321, 76, 5336, 9001];

    // string array example
    let y: [&str; 3] = ["Apple", "Banana", "Digger"];

    // future me why do i gotta type {:?} instead of just {}?
    println!("Number array: {:?}", x);
    println!("String array: {:?}", y);

    // printing specific index
    println!("But a Banana is a {}", y[1]);

    // ///////////////// Tuples
    //
    // Structure:
    // let variable: (type1, type2, type3...) = (val1, val2, val3);

    let a: (String, char, u8) = ("Africa".to_string(), 'j', 19);
    let b: (&str, char, u8) = ("Africa", 'j', 19);

    println!("String: {:?}", a);
    println!("&str {:?}", b);
    println!("he is {}", a.2);

    // ////////////////  Slices
    //
    // Structure:
    // let variable: &[type] = &[val1, val2, val3...]

    let c: &[i32] = &[5, 10, 15, 20, 25];
    let d: &[&str] = &["Cpu", "Psu", "Motherboard"];
    let e: &[&String] = &[&"Ram".to_string(), &"Cpu".to_string(), &"SSD".to_string()];

    println!("number slice: {:?}", c);
    println!("number slice: {:?}", d);
    println!("number slice: {:?}", e);

    // tired writing so some shits are left out
}
