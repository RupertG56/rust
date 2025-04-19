
fn main() {
    let mut buffer = Vec::new();
    
    
    for i in 0..100 {
        if i%15 == 0 {
            buffer.push("fizzbuzz".to_string());
        } else if i%3 == 0 {
            buffer.push("fizz".to_string());
        } else if i%5 == 0 {
            buffer.push("buzz".to_string());
        } else {
            buffer.push(format!("{}", i));
        }
    }
    
    for x in buffer.iter() {
        println!("{}", x);
    }
}
