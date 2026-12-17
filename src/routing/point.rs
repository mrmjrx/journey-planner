use crate::routing::{RoutingGroupCode, StationCRS};

#[derive(Debug, Eq, PartialEq, Hash, Clone)]
pub enum RoutingPoint {
    Station(StationCRS),            // NLC Code
    RoutingGroup(RoutingGroupCode), // Routing Group Code
}

impl RoutingPoint {
    pub fn is_routing_group_code(code: &str) -> bool {
        if !code.starts_with('G') { return false; }

        let checking_vec: Vec<char> = code.chars().collect::<Vec<_>>();

        if checking_vec.len() != 3 {
            return false;
        }

        checking_vec.get(1).unwrap().is_numeric() && checking_vec.get(2).unwrap().is_numeric()
    }

    pub fn from_code(code: &str) -> RoutingPoint {
        if Self::is_routing_group_code(code) {
            RoutingPoint::RoutingGroup(code.to_string())
        } else {
            RoutingPoint::Station(code.to_string())
        }
    }

    pub fn is_station(&self) -> bool {
        matches!(self, RoutingPoint::Station(_))
    }

    pub fn is_routing_group(&self) -> bool {
        matches!(self, RoutingPoint::RoutingGroup(_))
    }
}