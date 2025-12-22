use std::io::Write;
use std::fs::File;
use std::ops::{Add, Sub, Mul, Div};
//--------------Complex---------------
#[derive(Debug)]
#[derive(PartialEq)]
#[derive(Clone)]
struct Complex{
    real: f64,
    imag: f64
}

impl Complex{

    fn constr(real: f64, imag: f64) -> Complex{Complex{real, imag}}

    fn addi (&self, other: &Complex) -> Complex {
        Complex {
            real: self.real + other.real,
            imag: self.imag + other.imag
        }
    }

    fn subs (&self, other: &Complex) -> Complex {
        Complex{
            real: self.real - other.real,
            imag: self.imag - other.imag
        }
    }

    fn multi (&self, other: &Complex) -> Complex {
        Complex {
            real: self.real * other.real - self.imag * other.imag,
            imag: self.real * other.imag + self.imag * other.real
        }
    }

    fn divi (&self, other: &Complex) -> Complex {
        let denom = other.real * other.real + other.imag * other.imag;
        Complex{
            real: (self.real * other.real + self.imag * other.imag) / denom,
            imag: (self.imag * other.real - self.real * other.imag) / denom
        }
    }
    pub fn abs_sq(&self) -> f64 { self.real * self.real + self.imag * self.imag }

}
//dodac operatory - ok
impl Add for Complex {
    type Output = Complex;

    fn add(self, other: Complex) -> Complex {
        self.addi(&other)
    }
}

impl Sub for Complex {
    type Output = Complex;

    fn sub(self, other: Complex) -> Complex {
        self.subs(&other)
    }
}

impl Mul for Complex {
    type Output = Complex;

    fn mul(self, other: Complex) -> Complex {
        self.multi(&other)
    }
}

impl Div for Complex {
    type Output = Complex;

    fn div(self, other: Complex) -> Complex {
        self.divi(&other)
    }
}
//----------------Complex------------------

//----------------Image-----------------
#[derive(Clone)]
struct Color(u8, u8, u8);

impl Color {
    fn show_rgb(&self) -> (u8, u8, u8){
        (self.0,self.1,self.2)
    }
}

struct Image{
    width: usize,
    height: usize,
    data: Vec<Color>
}

impl Image {
    fn constr(width: usize, height: usize) -> Image {
        Image {
            width,
            height,
            data: vec![Color(255, 255, 255); width * height]
        }
    }

    //zmienic r,g,b na color - ok
    fn set_pixel(&mut self, width: usize, height: usize, color: Color) {
        if width >= self.width || height >= self.height { return; }
        let index = height * self.width + width;
        self.data[index] = color;
    }

    fn get_pixel(&self, width: usize, height: usize) -> Result<&Color, String> {
        if (width >= self.width) || (height >= self.height) {
            return Err(format!(
                "Pixel coordinates out of bounds: ({}, {}) for image {}x{}",
                width, height, self.width, self.height));
        }
        Ok(&self.data[self.width * height + width])
    }

    //uogólnić file path - ok?
    fn save_ppm(&self, filename: &str) -> std::io::Result<()> {
        let mut file = File::create(&format!("{}.ppm",filename))?;
        writeln!(file, "P3")?;
        writeln!(file, "{} {}", self.width, self.height)?;
        writeln!(file, "255")?;
        for y in 0..self.height {
            let mut line = String::new();
            for x in 0..self.width {
                let (r,g,b) = self.get_pixel(x,y).unwrap().show_rgb();
                line.push_str(&format!("{} {} {} ", r, g, b));
            }
            writeln!(file, "{}", line)?;
        }
        Ok(())
    }
}
//--------------Image---------------

//------------Conversion------------
fn pixel_coord_to_complex(width: usize, height: usize, max_width: usize, max_height: usize) -> Complex {
    let x = width as f64;
    let y = height as f64;
    let w = max_width as f64;
    let h = max_height as f64;

    //https://www.youtube.com/watch?v=45H71xfm5u8
    let r = (x - w / 2.) * (1. / (w / 4.));
    let i = - (y - h / 2.) * (1. / (h/4.));
    Complex::constr(r,i)

}
//-------------Conversion---------------
//------------Mandelbrot helper functions------------
fn count_iterations(max_iter: usize, c: &Complex) -> usize {
    let mut z = Complex::constr(0.0,0.0);
    let mut iter = 0;
    while iter < max_iter && z.abs_sq() <= 2. {
        z = z.multi(&z).addi(&c);
        iter += 1;
    }
    iter
}

fn choose_color(max_iter: usize, iter: usize) -> Color {
    if iter >= max_iter {
        Color(0u8, 0u8, 0u8)
    } else {
        // https://en.wikipedia.org/wiki/Plotting_algorithms_for_the_Mandelbrot_set
        let t = iter as f64 / max_iter as f64;

        // https://medium.com/@zen-zap/fractals-9bd35b7d0d96
        // wzory na r,g i b skopiowane z medium
        let r = (9. * (1.- t) * t * t * t * 255.) as u8;
        let g = (15. * (1. - t) * (1. - t) * t * t * 255.) as u8;
        let b = (8.5 * (1. - t) * (1. - t) * (1. - t) * t * 255.) as u8;
        Color(r, g, b)
    }
}
//------------Mandelbrot helper functions------------
//------------Mandelbrot set------------

//dodac mozliwosc generowania roznych fragmentow fraktala - ok
fn mandelbrot(width: usize, height: usize, max_iter: usize, output: &str,x_start: usize, x_end: usize, y_start: usize, y_end: usize ) -> std::io::Result<()> {
    let zoom_width = x_end - x_start;
    let zoom_height = y_end - y_start;

    let mut img = Image::constr(zoom_width, zoom_height);

    for y in y_start..y_end {
        for x in x_start..x_end {
            let c = pixel_coord_to_complex(x, y, width, height);
            let iter = count_iterations(max_iter,&c);
            //osobna funkcja - ok
            
            //osobna funkcja - ok
            //zamienic r,g,b na color - ok
            img.set_pixel(x - x_start, y-y_start, choose_color(max_iter,iter));
        }
    }
    img.save_ppm(output)
}
//------------Mandelbrot set------------


fn print_usage() -> (){
    eprintln!("Użycie: <width> <height> <max_iter> <output>(without '.ppm') Optional zoom: <start_width> <end_width> <start_height> <end_height>");
    eprintln!("Zasady: start_width <= end_width, start_height <= end_height, start/end_width should be within [0,width], start/end_height should be within [0,height]");
    eprintln!("Przykład: 800 600 1000 mandelbrot 100 500 200 600");
    std::process::exit(1);
}

fn handle_funny_people(width:usize,height:usize,x_start:usize, x_end:usize,y_start:usize,y_end:usize) -> (){
    if x_start > x_end {
        eprintln!("Błąd: x_start {} > x_end {}",x_start,x_end);
        print_usage();
    }
    else if y_start > y_end {
        eprintln!("Błąd: y_start {} > y_end {}",y_start,y_end);
        print_usage();
    }
    else if x_end>width {
        eprintln!("Błąd: x_end {} > width {}",x_end,width);
        print_usage();
    }
    else if y_end >height {
        eprintln!("Błąd: y_end {} > height {}",y_end,height);
        print_usage();
    }
}
fn main() {
    //let ob = Image::constr(200, 200);
    //ob.save_ppm("image").unwrap();
    // println!("{}  {}",pixel_coord_to_complex(500,500,800,600).real,pixel_coord_to_complex(500,500,800,600).imag)
    let args: Vec<String> = std::env::args().collect();

    //wypisac parametry, ktore trzeba wpisac - ok
    if args.len() != 5 && args.len() != 9 {
        print_usage();
    }

    let width: usize = args[1].parse().unwrap();
    let height: usize = args[2].parse().unwrap();
    let max_iter: usize = args[3].parse().unwrap();
    let output = args[4].as_str();

    let (x_start, x_end, y_start, y_end) = if args.len() == 9 {
        (
            args[5].parse::<usize>().unwrap(),
            args[6].parse::<usize>().unwrap(),
            args[7].parse::<usize>().unwrap(),
            args[8].parse::<usize>().unwrap(),
        )
    } else {
        (0, width, 0, height)
    };

    handle_funny_people(width,height,x_start, x_end,y_start,y_end);

    match mandelbrot(width, height, max_iter, output, x_start, x_end, y_start, y_end) {
        Ok(()) => println!("Zapisano"),
        Err(e) => eprintln!("Błąd zapisu: {}", e)}
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;


    #[test]
    fn test_complex_methods() {
        let a = Complex::constr(1.0, 2.0);
        let b = Complex::constr(3.0, 4.0);
        let sum = a.addi(&b);
        assert_eq!(sum, Complex::constr(4.0, 6.0));
        let prod = a.multi(&b);
        assert!((prod.real - (-5.0)).abs() < 1e-12);
        assert!((prod.imag - 10.0).abs() < 1e-12);
    }

    #[test]
    fn test_complex_ops (){
        let a = Complex::constr(1.0, 2.0);
        let b = Complex::constr(3.0, 4.0);
        let sum  = a.clone() + b.clone();
        assert_eq!(sum, Complex::constr(4.0, 6.0));
        let prod = a * b;
        assert!((prod.real - (-5.0)).abs() < 1e-12);
        assert!((prod.imag - 10.0).abs() < 1e-12);
    }

//zminic usuwanie plikow w testach lub usunąć - ok
//pliki będą się ciągle nadpisywały, więc nie musimy się nimi przejmować
    #[test]
    fn test_image_set_get_and_ppm_header() {
        let mut img = Image::constr(3, 2);
        img.set_pixel(0, 0, Color(255,0,0));
        img.set_pixel(2, 1, Color(0, 255, 128));
        let tmp = "test_output";
        img.save_ppm(tmp).unwrap();
        let content = fs::read_to_string(&format!("{}.ppm",tmp)).unwrap();
        assert!(content.starts_with("P3\n"));
        assert!(content.contains("3 2"));
    }

    #[test]
    fn test_generate_small_mandelbrot_file() {
        let out = "test_mandelbrot_64x48";
        let res = mandelbrot(64, 48, 100, out , 0 , 64, 0 ,48);
        assert!(res.is_ok());
    }

    #[test]
    fn test_generate_mandelbrot_zoom_file() {
        let out = "test_mandelbrot_zoomed";
        let res = mandelbrot(800, 800, 200, out , 300 , 600, 200 ,600);
        assert!(res.is_ok());
    }
}
