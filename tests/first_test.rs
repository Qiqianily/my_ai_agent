pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
fn main() {
    println!("this is the first test!");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_test() {
        assert_eq!(4, add(2, 2))
    }
}
