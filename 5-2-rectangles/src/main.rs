fn main() {
    let rect = Rectangle{width:30, height:50};

    println!("rect is {:?}", rect);

    println!(
        "The area of the rectangle is {} square pixels.",
        rect.area()
    );

    if rect.width() {
        println!("The rectangle has width {}", rect.width);
    }

    let r2 = Rectangle{width: 40, height: 4};
    let r3 = Rectangle{width: 20, height: 10};
    let r4 = Rectangle::square(15);

    for r in [r2, r3, r4] {
        if rect.can_hold(&r) {
            println!("{:?} fits within rect", r);
        } else {
            println!("{:?} does not fit within rect", r);
        }
    }
}

#[derive(Debug)]
struct Rectangle{
    width: u32,
    height: u32,
}

impl Rectangle {

    fn area(&self) -> u32 {
        dbg!(self.width * self.height)
    }

    fn width(&self) -> bool {
        self.width > 0
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height 
    }

    fn square(size: u32) -> Self {
        Rectangle{width:size, height:size}
    }

    fn set_width(&mut self, new_width: u32) {
        self.width = new_width;
    }

    fn set_height(&mut self, new_height: u32) {
        self.height = new_height;
    }
}