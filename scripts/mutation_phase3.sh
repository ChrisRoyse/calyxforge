#!/usr/bin/env bash
# Each line plants one fault and expects the named test binary to FAIL.
# A fault the tests do not notice is printed as SURVIVED. Files are restored by git.
set -uo pipefail
P=crates/autosense-pipeline/src; A=crates/autosense-assay/src
run() { # file, sed expression, package, test
  local f=$1 expr=$2 pkg=$3 test=$4
  sed -i "$expr" "$f"
  if git diff --quiet -- "$f"; then echo "NOT_APPLIED  $f  $expr"; return; fi
  if cargo test --release -q -p "$pkg" --test "$test" >/dev/null 2>&1; then echo "SURVIVED     $f  $expr"; else echo "killed       $f  $expr"; fi
  git checkout -q -- "$f"
}
run $P/sealed_test.rs 's/((c \* 10.0) as usize).min(9)/((c * 5.0) as usize).min(9)/' autosense-pipeline phase3_units
run $P/sealed_test.rs 's/(b.0 - b.1).abs() \/ n/(b.0 - b.1) \/ n/' autosense-pipeline phase3_units
run $P/sealed_test.rs 's/coverage: answered as f64/coverage: rows.len() as f64/' autosense-pipeline phase3_units
run $P/sealed_test.rs 's/let right = label == Some(c.y\[i\]);/let right = label.is_some();/' autosense-pipeline phase3_units
run $P/sealed_test.rs 's/sorted.sort_by(|a, b| a.arm.cmp(&b.arm));//' autosense-pipeline phase3_units
run $P/llm_import.rs 's/pub const MAX_DEPTH: usize = 6;/pub const MAX_DEPTH: usize = 7;/' autosense-pipeline phase3_units
run $P/llm_import.rs 's/pub const MAX_LEVELS: i64 = 12;/pub const MAX_LEVELS: i64 = 13;/' autosense-pipeline phase3_units
run $P/llm_import.rs 's/if i >= bound {/if i > bound {/' autosense-pipeline phase3_units
run $P/llm_import.rs 's/if values.iter().all(|v| \*v == values\[0\]) {/if false {/' autosense-pipeline phase3_units
run $P/llm_import.rs 's/let sign = if op == "add" { 1 } else { -1 };/let sign = 1;/' autosense-pipeline phase3_units
run $P/collisions.rs 's/c.y\[\*j\] != c.y\[i\] && c.group\[\*j\] != c.group\[i\]/c.group[*j] != c.group[i]/' autosense-pipeline phase3_units
run $P/collisions.rs 's/if used\[i\] || used\[j\] {/if false {/' autosense-pipeline phase3_units
run $P/collisions.rs 's/order.iter().take(n \/ 10)/order.iter().take(n \/ 5)/' autosense-pipeline phase3_units
run $A/stack.rs 's/\*o += v.exp() \/ per_seed.len() as f64/*o += v.exp()/' autosense-assay posteriors
run $A/stack.rs 's/\*o += v.exp() \/ per_seed.len() as f64/*o += (v * 0.5).exp() \/ per_seed.len() as f64/' autosense-assay posteriors
