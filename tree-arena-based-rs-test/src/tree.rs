#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(usize);

#[derive(Debug)]
pub struct Node {
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub name: String,
}

#[derive(Debug)]
pub struct SceneTree {
    nodes: Vec<Option<Node>>,
}

impl SceneTree {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn add_node(&mut self, name: impl Into<String>) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(Some(Node {
            parent: None,
            children: Vec::new(),
            name: name.into(),
        }));
        id
    }

    pub fn add_child(&mut self, parent: NodeId, child: NodeId) {
        self.nodes[parent.0].as_mut().unwrap().children.push(child);
        self.nodes[child.0].as_mut().unwrap().parent = Some(parent);
    }

    pub fn remove(&mut self, id: NodeId) {
        if let Some(node) = self.nodes[id.0].take() {
            if let Some(parent) = node.parent {
                let parent_node = self.nodes[parent.0].as_mut().unwrap();
                parent_node.children.retain(|&c| c != id);
            }
        }
    }

    pub fn traverse(&self, root: NodeId, f: &mut impl FnMut(NodeId, &Node)) {
        if let Some(node) = &self.nodes[root.0] {
            f(root, node);
            for &child in &node.children {
                self.traverse(child, f);
            }
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_node() {
        let mut tree = SceneTree::new();

        let a = tree.add_node("A");
        let b = tree.add_node("B");

        assert_eq!(a.0, 0);
        assert_eq!(b.0, 1);

        assert_eq!(tree.nodes[a.0].as_ref().unwrap().name, "A");
        assert_eq!(tree.nodes[b.0].as_ref().unwrap().name, "B");
    }

    #[test]
    fn test_add_child() {
        let mut tree = SceneTree::new();

        let parent = tree.add_node("Parent");
        let child1 = tree.add_node("Child1");
        let child2 = tree.add_node("Child2");

        tree.add_child(parent, child1);
        tree.add_child(parent, child2);

        let p = tree.nodes[parent.0].as_ref().unwrap();
        assert_eq!(p.children, vec![child1, child2]);

        let c1 = tree.nodes[child1.0].as_ref().unwrap();
        let c2 = tree.nodes[child2.0].as_ref().unwrap();

        assert_eq!(c1.parent, Some(parent));
        assert_eq!(c2.parent, Some(parent));
    }

    #[test]
    fn test_remove_detaches_from_parent() {
        let mut tree = SceneTree::new();

        let parent = tree.add_node("Parent");
        let child = tree.add_node("Child");

        tree.add_child(parent, child);

        tree.remove(child);

        // child should be gone
        assert!(tree.nodes[child.0].is_none());

        // parent should no longer list it
        let p = tree.nodes[parent.0].as_ref().unwrap();
        assert!(p.children.is_empty());
    }

    #[test]
    fn test_traverse_depth_first() {
        let mut tree = SceneTree::new();

        let root = tree.add_node("Root");
        let a = tree.add_node("A");
        let b = tree.add_node("B");
        let c = tree.add_node("C");

        tree.add_child(root, a);
        tree.add_child(root, b);
        tree.add_child(a, c);

        let mut visited = Vec::new();

        tree.traverse(root, &mut |id, node| {
            visited.push((id.0, node.name.clone()));
        });

        assert_eq!(
            visited,
            vec![
                (root.0, "Root".into()),
                (a.0, "A".into()),
                (c.0, "C".into()),
                (b.0, "B".into()),
            ]
        );
    }
}


