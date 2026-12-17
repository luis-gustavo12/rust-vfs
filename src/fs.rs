use std::cell::RefCell;
use std::rc::{Rc, Weak};



const INITIAL_CHILDREN_SIZE: usize = 15;

#[derive(Copy, Clone, Debug)]
pub enum NodeTypes {
    File,
    Directory,
}


struct Node {

    name: String,
    kind: NodeTypes,
    parent: Option<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
    count: usize,
}

impl Node {

    pub fn create_root(node_types: NodeTypes, name: String) -> Self {
        Self {
            name,
            kind: node_types,
            parent: None,
            children: RefCell::new(Vec::with_capacity(INITIAL_CHILDREN_SIZE)),
            count: 0
        }
    }

    pub fn create_node(node_types: NodeTypes, name: String, parent: &Rc<Node>) -> Node {

        Node {
            name,
            kind: NodeTypes::File,
            parent: Some(Rc::downgrade(parent)),
            children: RefCell::new(Vec::with_capacity(INITIAL_CHILDREN_SIZE)),
            count: 0,
        }

    }


    pub fn is_root(&self) -> bool {
        self.parent.is_none()
    }


}


struct Handler {
    node: Rc<Node>,
}


pub enum OperationType {

    Writing,
    Appending,

}

pub struct FileSystem {

    root: Rc<Node>,

}

impl FileSystem {


    pub fn new() -> Self {
        Self {
            root: Rc::new(Node::create_root(NodeTypes::Directory, "/".into()))
        }
    }

    fn validate_path(path: &str) -> Result<Vec<String>, String> {


        if !path.starts_with("/") {
            return Err("Invalid path!!".into());
        }

        let mut parts: Vec<String> = path.split("/").map(String::from).collect();

        if parts[0] == "" {
            parts.remove(0);
        }

        Ok(parts)

    }


    pub fn open(&mut self, path: &str) -> Result<(), String> {

        if !path.starts_with('/') {
            return Err("First character is not '/'".into());
        }

        let parts: Vec<String> = path.split('/').map(String::from).collect();

        if parts.is_empty() {
            return Err("Missing '/' for pathing!!".into());
        }


        let aux_node = &mut self.root;

        loop {

            let mut found = false;

            let s = aux_node.children.borrow_mut();

            for node in &*aux_node.children.borrow_mut() {

                if node.name == path {
                    found = true;
                    break;
                }

            }

            if found {

            }



        }


        Ok(())


    }

    pub fn create(&mut self, kind: NodeTypes, path: &str, entity_name: &str) {


        let rsl = Self::validate_path(path);

        if rsl.is_err() {
            return;
        }

        let parts = rsl.unwrap();

        let aux_iter_nodes = &self.root.children;

        // Insert the first one
        if aux_iter_nodes.borrow_mut().is_empty() {

            let mut i = 0;
            let mut last_node: Weak<Node> = Rc::downgrade(&self.root);

            for part in parts {

                let node = Node::create_node(
                  kind,
                  part,
                  &last_node.upgrade().unwrap()
                );

                let upgraded_node = last_node.upgrade().unwrap();

                upgraded_node.children.borrow_mut().push(Rc::new(node));

                last_node = Rc::downgrade(&upgraded_node.children.borrow_mut().last().unwrap());
                i += 1;

            }

        }

        let matching_parts_names = 0;
        




    }

}




