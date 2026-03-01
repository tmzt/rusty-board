use std::collections::HashMap;

use http::Method;

use crate::endpoint::Endpoint;

/// A node in the routing trie.
struct RouteNode<State: Send + Sync + 'static> {
    /// Static children keyed by path segment.
    static_children: HashMap<String, RouteNode<State>>,
    /// Dynamic parameter child (`:param`).
    param_child: Option<(String, Box<RouteNode<State>>)>,
    /// Handlers keyed by HTTP method.
    handlers: HashMap<Method, Box<dyn Endpoint<State>>>,
}

impl<State: Send + Sync + 'static> RouteNode<State> {
    fn new() -> Self {
        Self {
            static_children: HashMap::new(),
            param_child: None,
            handlers: HashMap::new(),
        }
    }
}

/// A trie-based path router.
pub struct Router<State: Send + Sync + 'static> {
    root: RouteNode<State>,
}

/// The result of a route lookup.
pub struct RouteMatch<'a, State: Send + Sync + 'static> {
    pub endpoint: &'a dyn Endpoint<State>,
    pub params: HashMap<String, String>,
}

impl<State: Send + Sync + 'static> Default for Router<State> {
    fn default() -> Self {
        Self::new()
    }
}

impl<State: Send + Sync + 'static> Router<State> {
    pub fn new() -> Self {
        Self {
            root: RouteNode::new(),
        }
    }

    /// Add a handler for a given path and method.
    pub fn add(
        &mut self,
        path: &str,
        method: Method,
        endpoint: impl Endpoint<State>,
    ) {
        let segments = Self::split_path(path);
        let mut node = &mut self.root;

        for segment in segments {
            if let Some(param_name) = segment.strip_prefix(':') {
                let param_name = param_name.to_string();
                if node.param_child.is_none() {
                    node.param_child = Some((param_name.clone(), Box::new(RouteNode::new())));
                }
                let (_, ref mut child) = node.param_child.as_mut().unwrap();
                node = child.as_mut();
            } else {
                node = node
                    .static_children
                    .entry(segment.to_string())
                    .or_insert_with(RouteNode::new);
            }
        }

        node.handlers.insert(method, Box::new(endpoint));
    }

    /// Look up a handler for a given path and method.
    pub fn lookup<'a>(
        &'a self,
        path: &str,
        method: &Method,
    ) -> Option<RouteMatch<'a, State>> {
        let segments = Self::split_path(path);
        let mut params = HashMap::new();
        let node = self.match_node(&self.root, &segments, &mut params)?;

        let endpoint = node.handlers.get(method)?;
        Some(RouteMatch {
            endpoint: endpoint.as_ref(),
            params,
        })
    }

    fn match_node<'a>(
        &'a self,
        node: &'a RouteNode<State>,
        segments: &[&str],
        params: &mut HashMap<String, String>,
    ) -> Option<&'a RouteNode<State>> {
        if segments.is_empty() {
            return Some(node);
        }

        let segment = segments[0];
        let rest = &segments[1..];

        // Static children have higher priority.
        if let Some(child) = node.static_children.get(segment) {
            if let Some(result) = self.match_node(child, rest, params) {
                return Some(result);
            }
        }

        // Try param child.
        if let Some((ref param_name, ref child)) = node.param_child {
            let mut params_copy = params.clone();
            params_copy.insert(param_name.clone(), segment.to_string());
            if let Some(result) = self.match_node(child, rest, &mut params_copy) {
                *params = params_copy;
                return Some(result);
            }
        }

        None
    }

    fn split_path(path: &str) -> Vec<&str> {
        path.split('/')
            .filter(|s| !s.is_empty())
            .collect()
    }
}
