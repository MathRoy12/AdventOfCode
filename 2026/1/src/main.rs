use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() -> std::io::Result<()> {
    let file = File::open("input.txt")?;
    let lines = BufReader::new(file).lines();
    let mut map: HashMap<String, usize> = HashMap::new();

    for line in lines.map_while(Result::ok) {
        if let Some(cpt) = map.get_mut(&line) {
            *cpt += 1;
        } else if !line.trim().is_empty() {
            map.insert(line, 1);
        }
    }

    let mut desc: Vec<(&String, &usize)> = map.iter().collect();
    desc.sort_by(|a, b| b.1.cmp(a.1).then_with(|| b.0.cmp(a.0)));

    let mut asc: Vec<(&String, &usize)> = map.iter().collect();
    asc.sort_by(|a, b| a.1.cmp(b.1).then_with(|| a.0.cmp(b.0)));

    let mut desc_cpt: usize = 1;
    for line in desc.into_iter().take(3).map(|(k, _)| k) {
        desc_cpt *= line.parse::<usize>().unwrap();
    }

    let mut asc_cpt: usize = 1;
    for line in asc.into_iter().take(3).map(|(k, _)| k) {
        asc_cpt *= line.parse::<usize>().unwrap();
    }

    println!("first part: {desc_cpt}");
    println!("second part: {asc_cpt}");
    Ok(())
}
