const ORDINALS: [&str; 12] = [
    "1st", "2nd", "3rd", "4th", "5th", "6th", "7th", "8th", "9th", "10th", "11th", "12th",
];

const GIFTS: [&str; 12] = [
    "A Partridge in a Pear Tree",
    "Two Turtle Doves",
    "Three French Hens",
    "Four Calling Birds",
    "Five Golden Rings",
    "Six Geese a-Laying",
    "Seven Swans a-Swimming",
    "Eight Maids a-Milking",
    "Nine Ladies Dancing",
    "Ten Lords a-Leaping",
    "Eleven Pipers Piping",
    "Twelve Drummers Drumming",
];

fn main() {
    for (day, ordinal) in ORDINALS.iter().enumerate() {
        println!("On the {ordinal} day of Christmas my true love gave to me:");
        for gift in (0..day).rev() {
            println!("{},", GIFTS[gift + 1]);
        }
        if day > 1 {
            print!("And ")
        }
        println!("{}\n", GIFTS[0])
    }
}
