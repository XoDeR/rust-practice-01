use crate::tree::SceneTree;

mod tree;

fn main() {
    println!("Tree");

    let tree = SceneTree::new();

    println!("{:?}", tree);
}
