// fn greet_world() {
//     let southern_germany = "Grüß Gott!";
//     let japan = "こんにちは";
//     let chinese = "你好";
//     let english: &str = "Hello";
//     let regions: [&str; 4] = [southern_germany, japan, chinese, english];
//     for region in regions.iter() {
//         println!("{}", region);
//     }
// }
// fn main() {
//     println!("Hello, world!");
//     greet_world();
// }
fn main() {
    let penguin_data = "\
    common name, length (cm)
    Little penguin,33
    Yellow-eyed penguin,65
    Fiordland penguin,60
    Invalid data,20
    ";

    let records = penguin_data.lines();

    for (i, record) in records.enumerate(){
        if i == 0 || record.trim().len() == 0 {
            continue;
        }

        let fields: Vec<_> = record
            .split(',')
            .map(|field| field.trim())
            .collect();

        if cfg!(debug_assertions) {
            eprint!("debug: {:?} -> {:?}\n", record, fields);
        }

        let name = fields[0];
        if let Ok(length) = fields[1].parse::<f32>() {
            println!("{}, {}cm", name, length);
        }
    }
}
