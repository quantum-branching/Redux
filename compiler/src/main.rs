mod backend;
mod frontend;

use frontend::parse_statement;

fn main() {
    println!("{:#?}", parse_statement("let e e;"));
}
