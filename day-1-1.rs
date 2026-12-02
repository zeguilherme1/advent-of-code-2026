use std::io;
use std::collections::HashMap;
use std::vec::Vec;

fn main() {

    // creating our vector
    let mut list = Vec::new();

    // reading input and pushing it into our vector
    let stdin = io::stdin();    
    for line in stdin.lines() {
        let value_str = line.unwrap();
        let value_int: i32 = value_str.parse().unwrap();
        
        list.push(value_int);
    }
   
    // creating a hash table to store the frequency
    // of each element
    let mut frequency: HashMap<i32, i32> = HashMap::new();
   

    // calculates the frequency
    for &value in &list {
        *frequency.entry(value).or_insert(0) += 1;
    }
    
    // creating a vector of pairs that stores the value
    // and the respective frequency
    //
    // (i think this part is not necessary but im learning
    // rust so idk how to access and uses the hashtable to
    // get the three most common elements
    let mut freq_vec: Vec<(&i32, &i32)> = frequency.iter().collect();
    freq_vec.sort_by(|a, b| b.1.cmp(a.1));

    // getting three most common elements
    let mut answer: i32 = 1;
    for i in 0..3 {
        let value_tuple = freq_vec[i];
       
        let (a, _) = value_tuple;
        
        answer *= a;
    }

    println!("{}", answer);
}
