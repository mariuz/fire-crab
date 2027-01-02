//! JOINS IN PARENTHESES, written as the chain that has the same rows.
//!
//! `A JOIN (B JOIN C ON ..) ON ..` joins two joins; what reads a FROM here,
//! and the compiler of statements, know a chain: one table more at each step.
//! Most of such trees have one:
//!
//! - what a parenthesis holds at the head of a chain is its beginning;
//! - a table joined to a parenthesis is the parenthesis joined to the table,
//!   LEFT and RIGHT exchanged;
//! - of two joins, where the condition names only the second's first table,
//!   that one is joined first, and the rest of it after.
//!
//! A `*` is said as the tables' own, in the order they were written in. A
//! tree without a chain stays as it is (refused where it is read).

use super::*;

enum Tree {
    Table(String),
    Join(Box<Tree>, &'static str, Box<Tree>, Option<String>),
}

struct Step {
    kind: &'static str,
    table: String,
    on: Option<String>,
}

/// The statement with its parenthesised joins as chains; `None` where there
/// is none of them, or none that can be.
pub(super) fn joins_as_chains(sql: &str) -> Option<String> {
    let up = mask_literals(&sql.to_ascii_uppercase());
    if up.len() != sql.len() || find_word(&up, "JOIN", 0).is_none() {
        return None;
    }
    let (proj, table, ..) = split_query(sql)?;
    let masked = mask_literals(&table.to_ascii_uppercase());
    if !holds_join(&masked) {
        return None;
    }
    let (mut items, mut order) = (Vec::new(), Vec::new());
    for item in split_top_level_commas(table) {
        let tree = Reader { text: item, up: mask_literals(&item.to_ascii_uppercase()), at: 0 }.whole()?;
        tables(&tree, &mut order);
        items.push(chain(tree)?.into_iter().enumerate().map(|(n, s)| match (n, s.on) {
            (0, _) => s.table,
            (_, Some(on)) => format!(" {} JOIN {} ON {on}", s.kind, s.table),
            (_, None) => format!(" CROSS JOIN {}", s.table),
        }).collect::<String>());
    }
    let start = proj.as_ptr() as usize - sql.as_ptr() as usize;
    let at = table.as_ptr() as usize - sql.as_ptr() as usize;
    let list = split_top_level_commas(proj)
        .iter()
        .map(|i| {
            let item = i.trim();
            let head = item.strip_suffix('*').map(str::trim_end);
            match head {
                // (a product has something before its `*`, a limit a number)
                Some(h) if h.is_empty() || h.ends_with(|c: char| c.is_ascii_digit() || c == ')') || ["DISTINCT", "ALL"].iter().any(|w| h.eq_ignore_ascii_case(w)) => {
                    let all: Vec<String> = order.iter().map(|t| format!("{t}.*")).collect();
                    format!("{h} {}", all.join(", "))
                }
                _ => i.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(",");
    Some(format!("{}{list}{}{}{}", &sql[..start], &sql[start + proj.len()..at], items.join(", "), &sql[at + table.len()..]))
}

/// Is there a parenthesis that holds a join, and no query?
fn holds_join(masked: &str) -> bool {
    masked.match_indices('(').any(|(k, _)| {
        let Some(end) = matching_paren(masked.as_bytes(), k) else { return false };
        let inside = &masked[k + 1..end];
        let first = inside.trim_start_matches(|c: char| c == '(' || c.is_whitespace());
        paren_depth_at(masked, k) == 0 && !["SELECT", "WITH"].iter().any(|w| find_word(first, w, 0) == Some(0)) && find_word_depth0(inside, "JOIN", 0).is_some()
    })
}

fn tables(t: &Tree, out: &mut Vec<String>) {
    match t {
        Tree::Table(t) => out.push(name_of(t)),
        Tree::Join(l, _, r, _) => {
            tables(l, out);
            tables(r, out);
        }
    }
}

/// What the columns of a table are written under.
fn name_of(table: &str) -> String {
    table.split_whitespace().last().unwrap_or(table).to_string()
}

fn chain(t: Tree) -> Option<Vec<Step>> {
    let (l, kind, r, on) = match t {
        Tree::Table(table) => return Some(vec![Step { kind: "INNER", table, on: None }]),
        Tree::Join(l, kind, r, on) => (chain(*l)?, kind, chain(*r)?, on),
    };
    let (mut one, mut two) = (l, r);
    if two.len() == 1 {
        two[0].kind = kind;
        two[0].on = on;
        one.append(&mut two);
        return Some(one);
    }
    if one.len() == 1 {
        one[0].kind = match kind {
            "LEFT" => "RIGHT",
            "RIGHT" => "LEFT",
            k => k,
        };
        one[0].on = on;
        two.append(&mut one);
        return Some(two);
    }
    if kind != "INNER" || two[1..].iter().any(|s| !matches!(s.kind, "INNER" | "LEFT")) {
        return None;
    }
    // (parameters are counted in the order of the text)
    let asks = |on: &Option<String>| on.as_ref().is_some_and(|c| mask_literals(c).contains('?'));
    if asks(&on) || two.iter().any(|s| asks(&s.on)) {
        return None;
    }
    let early = on.as_ref().is_none_or(|c| names_only(c, one.iter().map(|s| name_of(&s.table)).chain([name_of(&two[0].table)]).collect()));
    if early {
        two[0].on = on;
    } else if two[1..].iter().all(|s| s.kind == "INNER") {
        let last = two.last_mut()?;
        last.on = match (last.on.take(), on) {
            (Some(a), Some(b)) => Some(format!("({a}) AND ({b})")),
            (a, b) => a.or(b),
        };
    } else {
        return None;
    }
    one.append(&mut two);
    Some(one)
}

/// Does a condition name columns of these tables only, each with its table?
fn names_only(cond: &str, of: Vec<String>) -> bool {
    let all = std::cell::Cell::new(true);
    map_column_refs(cond, &|q, _| {
        all.set(all.get() && q.is_some_and(|q| of.iter().any(|t| t.eq_ignore_ascii_case(q))));
        None
    });
    all.get()
}

struct Reader<'a> {
    text: &'a str,
    up: String,
    at: usize,
}

impl Reader<'_> {
    fn whole(mut self) -> Option<Tree> {
        let t = self.join()?;
        self.up[self.at..].trim().is_empty().then_some(t)
    }

    fn word(&mut self, w: &str) -> bool {
        let skip = self.up.len() - self.up[self.at..].trim_start().len();
        let is = find_word(&self.up[skip..], w, 0) == Some(0);
        if is {
            self.at = skip + w.len();
        }
        is
    }

    /// Up to the next of these words outside parentheses.
    fn until(&mut self, words: &[&str]) -> String {
        let end = words
            .iter()
            .filter_map(|w| {
                let mut from = 0;
                // (LEFT and RIGHT are functions too)
                while let Some(k) = find_word_depth0(&self.up[self.at..], w, from) {
                    if !self.up[self.at + k + w.len()..].trim_start().starts_with('(') || *w == "ON" || *w == "JOIN" {
                        return Some(k);
                    }
                    from = k + w.len();
                }
                None
            })
            .min()
            .map_or(self.up.len(), |k| self.at + k);
        let s = self.text[self.at..end].trim().to_string();
        self.at = end;
        s
    }

    fn join(&mut self) -> Option<Tree> {
        const KINDS: [&str; 6] = ["JOIN", "LEFT", "RIGHT", "FULL", "INNER", "CROSS"];
        let mut l = self.operand()?;
        loop {
            let cross = self.word("CROSS");
            let kind = match () {
                _ if self.word("LEFT") => "LEFT",
                _ if self.word("RIGHT") => "RIGHT",
                _ if self.word("FULL") => "FULL",
                _ => "INNER",
            };
            if kind == "INNER" { self.word("INNER") } else { self.word("OUTER") };
            if !self.word("JOIN") {
                return Some(l);
            }
            let r = self.operand()?;
            let on = match cross {
                true => None,
                false if self.word("ON") => Some(self.until(&KINDS)),
                false => return None,
            };
            l = Tree::Join(Box::new(l), kind, Box::new(r), on);
        }
    }

    fn operand(&mut self) -> Option<Tree> {
        let skip = self.up.len() - self.up[self.at..].trim_start().len();
        if self.up[skip..].starts_with('(') && !["SELECT", "WITH"].iter().any(|w| find_word(self.up[skip..].trim_start_matches(|c: char| c == '(' || c.is_whitespace()), w, 0) == Some(0)) {
            let end = matching_paren(self.up.as_bytes(), skip)?;
            let t = Reader { text: &self.text[skip + 1..end], up: self.up[skip + 1..end].to_string(), at: 0 }.whole()?;
            self.at = end + 1;
            return Some(t);
        }
        let t = self.until(&["ON", "JOIN", "LEFT", "RIGHT", "FULL", "INNER", "CROSS", "NATURAL", "USING"]);
        (!t.is_empty()).then_some(Tree::Table(t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_of_joins_is_a_chain() {
        let of = |s: &str| joins_as_chains(s).unwrap_or_default();
        assert_eq!(of("select a.x from a join b on a.x = b.x"), "");
        assert_eq!(of("select a.x from (a join b on a.x = b.x) left join c on c.x = 1"), "select a.x from a INNER JOIN b ON a.x = b.x LEFT JOIN c ON c.x = 1");
        assert_eq!(of("select * from a left join (b join c on b.x = c.x) on a.x = c.x where 1=1"), "select  a.*, b.*, c.* from b INNER JOIN c ON b.x = c.x RIGHT JOIN a ON a.x = c.x where 1=1");
        assert_eq!(
            of("select 1 from a join b on a.x = b.x join (c left join d on c.x = d.x) on c.y = a.y"),
            "select 1 from a INNER JOIN b ON a.x = b.x INNER JOIN c ON c.y = a.y LEFT JOIN d ON c.x = d.x"
        );
        assert_eq!(of("select 1 from a join b on a.x = b.x left join (c join d on c.x = d.x) on c.y = a.y"), "");
    }
}
