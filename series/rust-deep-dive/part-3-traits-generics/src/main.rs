use typestate::conn::Conn;
use typestate::shapes::{Circle, Shape, Square, total_dyn, total_static};

fn main() {
    let mut c = Conn::new("db.internal:5432").open();
    c.send("SELECT 1");
    let c = c.close();
    println!("{} sent {:?}", c.addr(), c.sent());
    // c.send("again"); // E0599: no method `send` for Conn<Closed>

    let squares = [Square(1.0), Square(2.0)];
    let mixed: Vec<Box<dyn Shape>> =
        vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    println!("static: {:.2}", total_static(&squares));
    println!("dyn:    {:.2}", total_dyn(&mixed));
    println!("{}", Circle(2.0).describe());
}
