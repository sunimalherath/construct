fn main() {
    println!("{}", calculate(4));
    println!("{}", coins_total_for(4));
}

fn calculate(days_till: i32) -> i32 {
    let _day = 1;
    let mut total = 1;

    for _day in 1..days_till {
        total *= 2;
    }

    total
}

// recursive
// on day n, the number of coins is equal to 2 times the number of coins on day n-1
fn coins_total_for(day: i32) -> i32 {
    if day == 1 {
        1
    } else {
        2 * coins_total_for(day - 1)
    }
}
