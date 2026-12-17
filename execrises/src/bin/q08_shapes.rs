fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { r: 1.0 }),
        Box::new(Rect { w: 3.0, h: 4.0 }),
        Box::new(Triangle {
            a: 3.0,
            b: 4.0,
            c: 5.0,
        }),
    ];

    println!("{}面積 {:.2}", shapes[0].name(), shapes[0].area());
    println!("{}面積 {:.2}", shapes[1].name(), shapes[1].area());
    println!("{}面積 {:.2}", shapes[2].name(), shapes[2].area());
    println!("total_area {:.2}", total_area(&shapes));
    println!("largest {}", largest(&shapes).unwrap().name());

    // `&Circle`、`&dyn Shape`、`Box<Circle>`、`Box<dyn Shape>`
    println!(
        "&Circle {} &dyn Shape {} Box<Circle> {} Box<Rect> {} Box<Triangle> {}",
        std::mem::size_of::<&Circle>(),
        std::mem::size_of::<&dyn Shape>(),
        std::mem::size_of::<Box<Circle>>(),
        std::mem::size_of::<Box<Rect>>(),
        std::mem::size_of::<Box<Triangle>>(),
    );

    let c = Circle { r: 1.0 };
    let r = Rect { w: 3.0, h: 4.0 };
    let t = Triangle {
        a: 3.0,
        b: 4.0,
        c: 5.0,
    };

    print_static(&c);
    print_impl(&c);
    print_dyn(&c);

    print_static(&r);
    print_impl(&r);
    print_dyn(&r);

    print_static(&t);
    print_impl(&t);
    print_dyn(&t);

    for shape in shapes {
        print_dyn(&*shape);
    }
}

fn print_static<T: Shape>(s: &T) {
    println!("{}", s.describe())
}
fn print_impl(s: &impl Shape) {
    println!("{}", s.describe())
}
fn print_dyn(s: &dyn Shape) {
    println!("{}", s.describe())
}
fn sum_same<T: Shape>(items: &[T]) -> f64 {
    items.iter().map(|x| x.area()).sum()
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|x| x.area()).sum()
}
fn largest(shapes: &[Box<dyn Shape>]) -> Option<&dyn Shape> {
    if let Some(s) = shapes.iter().max_by(|a, b| a.area().total_cmp(&b.area())) {
        return Some(&**s);
    }
    None
}
trait Shape {
    fn name(&self) -> String;
    fn area(&self) -> f64;
    // 有預設實作的方法
    fn describe(&self) -> String {
        format!("{} 面積 {:.2}", self.name(), self.area())
    }
}

struct Circle {
    r: f64,
}

impl Shape for Circle {
    fn name(&self) -> String {
        String::from("圓")
    }

    fn area(&self) -> f64 {
        self.r.powi(2) * std::f64::consts::PI
    }
}

struct Rect {
    w: f64,
    h: f64,
}

impl Shape for Rect {
    fn name(&self) -> String {
        String::from("矩形")
    }
    fn area(&self) -> f64 {
        self.w * self.h
    }
}

impl std::fmt::Display for Rect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rect({:.2}×{:.2})", self.w, self.h)
    }
}

struct Triangle {
    a: f64,
    b: f64,
    c: f64,
}

impl Shape for Triangle {
    fn name(&self) -> String {
        String::from("三角形")
    }
    fn area(&self) -> f64 {
        let s = (self.a + self.b + self.c) / 2.0;
        (s * (s - self.a) * (s - self.b) * (s - self.c)).sqrt()
    }
    fn describe(&self) -> String {
        format!(
            "{} 三邊 {:.2} {:.2} {:.2} 面積 {:.2}",
            self.name(),
            self.a,
            self.b,
            self.c,
            self.area()
        )
    }
}
