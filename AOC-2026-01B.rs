use std::collections::{
  BTreeMap,
  HashMap,
  HashSet,
};
use std::io;
use std::io::BufRead;

fn upgrade_tier(tiers: &mut BTreeMap<u64, HashSet<u64>>, value: u64, tier_old: u64, tier_new: u64) {
  if let Some(siblings) = tiers.get_mut(&tier_old) {
    siblings.remove(&value);
  }

  if let Some(siblings) = tiers.get_mut(&tier_new) {
    siblings.insert(value);
  } else {
    tiers.insert(tier_new, HashSet::from([value]));
  }
}

fn insert(nodes: &mut HashMap<u64, u64>, tiers: &mut BTreeMap<u64, HashSet<u64>>, value: u64) {
  if let Some(tier) = nodes.get_mut(&value) {
    let tier_old = *tier;
    *tier += 1;
    upgrade_tier(tiers, value, tier_old, *tier);
  } else {
    nodes.insert(value, 1);
    upgrade_tier(tiers, value, 0, 1);
  }
}

fn main() {
  let mut nodes: HashMap<u64, u64> = HashMap::new();
  let mut tiers: BTreeMap<u64, HashSet<u64>> = BTreeMap::new();

  let stdin = io::stdin();
  let mut lines = stdin.lock().lines();
  while let Some(Ok(line)) = lines.next() {
    let value = line.parse::<u64>().unwrap();
    insert(&mut nodes, &mut tiers, value);
  }

  let mut product = 1;
  let mut count = 0;

  while count < 3 && !tiers.is_empty() {
    if let Some((_, siblings)) = tiers.pop_first() {
      for value in siblings.iter() {
        product *= value;
        count += 1;
      }
    }
  }

  if count != 3 {
    panic!("invalid input: there are not three least common elements")
  }

  println!("{}", product);
}
