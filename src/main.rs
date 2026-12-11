#[derive(Debug)]
struct Fahrenheit(f64);

#[derive(Debug)]
struct Celsius(f64);

trait Convert<T> {
    fn convert(&self) -> T;
}

impl Convert<Celsius> for Fahrenheit {
    fn convert(&self) -> Celsius {
        Celsius((self.0 - 32.0) * 5.0 / 9.0)
    }
}

impl Convert<Fahrenheit> for Fahrenheit {
    fn convert(&self) -> Fahrenheit {
        Fahrenheit(self.0)
    }
}

impl Convert<Fahrenheit> for Celsius {
    fn convert(&self) -> Fahrenheit {
        Fahrenheit(self.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let f = Fahrenheit(100.0);
    let c = Celsius(100.0);

    let ftoc: Celsius = f.convert();
    let ftof: Fahrenheit = f.convert();

    println!("{:?} are {:?}", f, Convert::<Celsius>::convert(&f));
    println!("{:?} are {:?}", c, c.convert());
}
