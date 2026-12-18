use engine;

fn main() {
    //println!("Hello, world!");
    let introduction = "Hello, welcome to the dungeon crawler. I hope you are ready for some excitement!";
    println!("{}", introduction);

    let engine_instance = engine::CliInterface::new();

    loop {

        engine_instance.nextLine();

    }
}
