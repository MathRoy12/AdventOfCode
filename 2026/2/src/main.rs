mod enums;
mod part1;
mod part2;

fn main() -> std::io::Result<()> {
    let res1 = part1::res();
    let res2 = part2::res();
    println!("part: {res1}");
    println!("part: {res2}");
    Ok(())
}
