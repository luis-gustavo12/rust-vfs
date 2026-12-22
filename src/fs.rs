use std::cell::RefCell;
use std::fmt::{write, Display, Formatter};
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

        Ok(path
            .split('/')
            .filter(|p| !p.is_empty())
            .map(String::from).collect())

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

        // the auxiliar root. I need the root, so that I don't get borrowship problems
        let mut aux_iter_node_root = Rc::clone(&self.root);

        // Insert the first one
        if aux_iter_node_root.children.borrow().is_empty() {

            let mut _i = 0;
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
                _i += 1;

            }

            return;

        }

        let mut matching_parts_names = 0;
        let mut stop = false;
        let mut found = false;
        let mut aux_node: Option<Rc<Node>> = None;

        while !stop {

            let node_parts: Vec<Rc<Node>> = aux_iter_node_root.children.borrow().iter().map(|node| {
                node.clone()
            }).collect();

            if node_parts.is_empty() {
               let new_node = Node::create_node(
                   NodeTypes::File,
                   entity_name.into(),
                   &aux_iter_node_root
               );
                aux_iter_node_root.as_ref().children.borrow_mut().push(Rc::new(new_node));
                stop = false;
                break;
            }

            for n in node_parts.clone() {
                println!("Name: {}", n.name);

                if n.name == parts[matching_parts_names] {
                    found = true;
                    aux_node = Some(n.clone());
                    matching_parts_names += 1;
                    break;
                }

            }

            drop(node_parts);

            if found == true {
                aux_iter_node_root = Rc::clone(aux_node.as_ref().unwrap());
                continue;
            }


            // if it got here, it s a totally new branch

            loop {

                let new_node = Node::create_node(
                    if matching_parts_names >= parts.len() { NodeTypes::Directory } else { NodeTypes::File },
                    parts[matching_parts_names].clone(),
                    &Rc::clone(&aux_iter_node_root),
                );

                let child = Rc::new(new_node);

                aux_iter_node_root.as_ref().children.borrow_mut().push(Rc::clone(&child));
                aux_iter_node_root = child;
                matching_parts_names += 1;

                if matching_parts_names >= parts.len() {
                    stop = true;
                    break;
                }
            }


        }




    }

}

impl Display for Node {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[Name: {}, Type: {:?}, Is Root {}]", self.name, self.kind, self.parent.is_none())

        if !self.children.borrow().is_empty() {
           write!(f, "---------->");
        }


    }
}

impl Display for FileSystem {

    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {

        let mut aux_iter_node = &Rc::clone(&self.root);

        write!(f, "{}", aux_iter_node)?;

        while !aux_iter_node.children.borrow().is_empty() {





        }



        write!(f, "Hello")




    }
}




