// 자유 실습: 구조체, 벡터, 반복자, 파일 쓰기를 한 번에 보는 예제
//   rustc grades.rs && ./grades && cat grades.csv
use std::fs::File;
use std::io::{self, Write};

struct Student {
    name: &'static str,
    scores: [u32; 3],
}

impl Student {
    fn average(&self) -> f64 {
        self.scores.iter().sum::<u32>() as f64 / self.scores.len() as f64
    }
}

fn grade(average: f64) -> char {
    match average {
        a if a >= 90.0 => 'A',
        a if a >= 80.0 => 'B',
        a if a >= 70.0 => 'C',
        _ => 'F',
    }
}

fn main() -> io::Result<()> {
    let students = vec![
        Student { name: "Mina", scores: [95, 88, 92] },
        Student { name: "Joon", scores: [72, 65, 80] },
        Student { name: "Sora", scores: [85, 90, 78] },
    ];

    let mut file = File::create("grades.csv")?;
    writeln!(file, "name,average,grade")?;
    for s in &students {
        let avg = s.average();
        println!("{:<6} {:>6.2} {}", s.name, avg, grade(avg));
        writeln!(file, "{},{:.2},{}", s.name, avg, grade(avg))?;
    }
    let best = students
        .iter()
        .max_by(|a, b| a.average().total_cmp(&b.average()))
        .expect("no students");
    println!("best: {}", best.name);
    Ok(())
}
