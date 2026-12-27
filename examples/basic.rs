fn main() {
    use spectral_graph_v2::{fibonacci_team, grow_team, team_health};

    let team = fibonacci_team(6).unwrap(); // 13 agents
    let grown = grow_team(&team, 3).unwrap();
    println!("{:.3} -> {:.3}", team_health(&team), team_health(&grown));
}
