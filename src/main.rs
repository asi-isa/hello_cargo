#[derive(Debug)]
struct Fahrenheit(f64);

#[derive(Debug)]
struct Celsius(f64);

trait Convert {
    type Output;

    fn convert(&self) -> Self::Output;
}

impl Convert for Fahrenheit {
    type Output = Celsius;

    fn convert(&self) -> Self::Output {
        Celsius((self.0 - 32.0) * 5.0 / 9.0)
    }
}

impl Convert for Celsius {
    type Output = Fahrenheit;

    fn convert(&self) -> Self::Output {
        Fahrenheit(self.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let f = Fahrenheit(100.0);
    let c = Celsius(100.0);

    println!("{:?} are {:?}", f, f.convert());
    println!("{:?} are {:?}", c, c.convert());
}
