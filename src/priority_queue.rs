use log::error;
use std::collections::{HashMap, HashSet};

pub trait PriorityNode {
    fn get_key(&self) -> &str;
    fn get_path_cost(&self) -> u32;
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct PriorityQueueNode<T>
where
    T: PriorityNode,
{
    pub graph_node: T,
    pub first_child: Option<String>,
    pub prev_sibling_or_parent: Option<String>,
    pub next_sibling: Option<String>,
}

impl<T: PriorityNode> PriorityQueueNode<T> {
    pub fn from_graph_node(graph_node: T) -> Self {
        Self {
            graph_node,
            first_child: None,
            prev_sibling_or_parent: None,
            next_sibling: None,
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PriorityQueue<T>
where
    T: PriorityNode,
{
    queue_head: Option<String>,
    graph_nodes: HashMap<String, PriorityQueueNode<T>>,
    completed_nodes: HashSet<String>,
}

impl<T: PriorityNode> PriorityQueue<T> {
    pub fn new() -> Self {
        Self {
            queue_head: None,
            graph_nodes: HashMap::new(),
            completed_nodes: HashSet::new(),
        }
    }

    pub fn enqueue_or_decrease_value(&mut self, node: T) {
        if self.completed_nodes.contains(node.get_key()) {
            return;
        }

        if !self.graph_nodes.contains_key(node.get_key()) {
            return self.insert(node.get_key().to_string(), node);
        }

        let curr_path_cost: u32 = self
            .get_path_cost(node.get_key())
            .expect("Already ensured nlc_code refers to a valid heap element");
        if curr_path_cost < node.get_path_cost() {
            return; // cheaper route already in heap
        }

        self.decrease_key(node.get_key().to_string(), node);
    }

    pub fn dequeue(&mut self) -> Option<T> {
        let graph_node: T = self.delete_min()?;

        self.completed_nodes
            .insert(graph_node.get_key().to_string());

        Some(graph_node)
    }

    pub fn peek(&self) -> Option<&T> {
        Some(&self.find_min()?.graph_node)
    }

    pub fn len(&self) -> usize {
        self.graph_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn meld(&mut self, heap1_nlc: String, heap2_nlc: String) -> String {
        // trace!("meld {heap1_nlc} {heap2_nlc}");

        if self.get_path_cost(&heap1_nlc) < self.get_path_cost(&heap2_nlc) {
            self.meld_parent_child(&heap1_nlc, &heap2_nlc);
            return heap1_nlc;
        }

        self.meld_parent_child(&heap2_nlc, &heap1_nlc);
        heap2_nlc
    }

    fn meld_parent_child(&mut self, parent_nlc: &str, child_nlc: &str) {
        // trace!("meld_parent_child {parent_nlc} {child_nlc}");

        let parent_node: &mut PriorityQueueNode<T> = self
            .graph_nodes
            .get_mut(parent_nlc)
            .expect("meld_parent_child parent must be a valid heap element");

        let curr_first_child: Option<String> =
            parent_node.first_child.replace(child_nlc.to_string());
        parent_node.prev_sibling_or_parent = None;
        parent_node.next_sibling = None;

        let child_node: &mut PriorityQueueNode<T> = self
            .graph_nodes
            .get_mut(child_nlc)
            .expect("meld_parent_child child must be a valid heap element");
        child_node.prev_sibling_or_parent = Some(parent_nlc.to_string());
        child_node.next_sibling.clone_from(&curr_first_child);

        if let Some(curr_first_child_nlc) = curr_first_child {
            let original_child_node: &mut PriorityQueueNode<T> = self
                .graph_nodes
                .get_mut(&curr_first_child_nlc)
                .expect("Heap element pointers must be valid");
            original_child_node.prev_sibling_or_parent = Some(child_nlc.to_string());
        }
    }

    fn insert(&mut self, node_key: String, graph_node: T) {
        // trace!("insert {nlc_code}");

        if self.queue_head.is_none() {
            self.graph_nodes.insert(
                node_key.clone(),
                PriorityQueueNode::from_graph_node(graph_node),
            );
            self.queue_head = Some(node_key);
            return;
        }

        let queue_head: String = self
            .queue_head
            .clone()
            .expect("Already ensured self.queue_head is not None");
        let queue_head_root: &mut PriorityQueueNode<T> = self
            .graph_nodes
            .get_mut(&queue_head)
            .expect("self.queue_head must be a valid node");
        let curr_first_child: Option<String> =
            queue_head_root.first_child.replace(node_key.clone());

        if let Some(curr_first_child_nlc) = curr_first_child.as_ref() {
            let curr_first_child_node: &mut PriorityQueueNode<T> = self
                .graph_nodes
                .get_mut(curr_first_child_nlc)
                .expect("Heap element pointers must be valid");
            curr_first_child_node.prev_sibling_or_parent = Some(node_key.clone());
        }

        let node: PriorityQueueNode<T> = PriorityQueueNode {
            graph_node,
            prev_sibling_or_parent: Some(queue_head),
            next_sibling: curr_first_child,
            first_child: None,
        };

        self.graph_nodes.insert(node_key, node);
    }

    fn delete_min(&mut self) -> Option<T> {
        // trace!("delete_min (queue_head={:?})", self.queue_head);

        let head: PriorityQueueNode<T> = self
            .graph_nodes
            .remove(self.queue_head.as_ref()?)
            .expect("self.queue_head must be a valid heap element");

        if head.first_child.is_none() {
            self.queue_head = None;
            return Some(head.graph_node);
        }

        self.queue_head = Some(
            self.merge_siblings(
                head.first_child
                    .expect("Already ensured head.first_child is not None"),
            ),
        );
        Some(head.graph_node)
    }

    fn merge_siblings(&mut self, first_sibling: String) -> String {
        // trace!("merge_siblings {first_sibling}");

        let next_sibling: Option<String> = self
            .graph_nodes
            .get(&first_sibling)
            .expect("merge_siblings must only be called on valid heap elements")
            .next_sibling
            .clone();

        if next_sibling.is_none() {
            return first_sibling; // 'pair' of first_sibling and None are already merged
        }

        let next_sibling: String = next_sibling.expect("Already ensured next_sibling is not None");
        let future_sibling: Option<String> = self
            .graph_nodes
            .get(&next_sibling)
            .expect("Heap element pointers must be valid")
            .next_sibling
            .clone();

        if future_sibling.is_none() {
            return self.meld(first_sibling, next_sibling);
        }

        let future_sibling: String =
            future_sibling.expect("Already ensured next sibling is not None");
        let merged_sibling_pair: String = self.meld(first_sibling, next_sibling);
        let merged_future_siblings: String = self.merge_siblings(future_sibling);

        self.meld(merged_sibling_pair, merged_future_siblings)
    }

    fn decrease_key(&mut self, node_key: String, new_node: T) {
        // trace!("decrease_key {nlc_code}");

        // assume that new_details offers cheaper routing to the old details
        if self.queue_head_is(&node_key) {
            // heap property cannot be violated if currently dealing with head
            let curr_node: &mut PriorityQueueNode<T> = self
                .graph_nodes
                .get_mut(&node_key)
                .expect("decrease_key should only be executed on valid heap elements");
            curr_node.graph_node = new_node;
            return;
        }

        let PriorityQueueNode {
            graph_node: _,
            first_child,
            next_sibling,
            prev_sibling_or_parent,
        } = self
            .graph_nodes
            .remove(&node_key)
            .expect("decrease_key should only be executed on valid heap elements");

        if let Some(next_nlc) = next_sibling.as_ref() {
            let next_node: &mut PriorityQueueNode<T> = self
                .graph_nodes
                .get_mut(next_nlc)
                .expect("Heap element pointers must be valid");
            next_node
                .prev_sibling_or_parent
                .clone_from(&prev_sibling_or_parent);
        }

        if let Some(prev_nlc) = prev_sibling_or_parent.as_ref() {
            let prev_node: &mut PriorityQueueNode<T> = self
                .graph_nodes
                .get_mut(prev_nlc)
                .expect("Heap element pointers must be valid");

            if prev_node.first_child.as_ref() == Some(&node_key) {
                prev_node.first_child.clone_from(&next_sibling);
            } else if prev_node.next_sibling.as_ref() == Some(&node_key) {
                prev_node.next_sibling.clone_from(&next_sibling);
            } else {
                panic!("prev_node must have next or parent elem as node");
            }
        }

        let node: PriorityQueueNode<T> = PriorityQueueNode {
            graph_node: new_node,
            first_child,
            prev_sibling_or_parent: None,
            next_sibling: None,
        };

        self.graph_nodes.insert(node_key.clone(), node);

        let new_queue_head: String = self.meld(
            self.queue_head
                .clone()
                .expect("Already ensured queue_head is not None"),
            node_key,
        );
        self.queue_head = Some(new_queue_head);
    }

    fn find_min(&self) -> Option<&PriorityQueueNode<T>> {
        // trace!("find_min");
        self.graph_nodes.get(self.queue_head.as_ref()?)
    }

    fn get_path_cost(&self, node_key: &str) -> Option<u32> {
        // trace!("get_total_fare_to_station {dest_nlc}");
        Some(self.graph_nodes.get(node_key)?.graph_node.get_path_cost())
    }

    fn queue_head_is(&self, node_key: &str) -> bool {
        self.queue_head
            .as_ref()
            .is_some_and(|head: &String| node_key == head)
    }
}
