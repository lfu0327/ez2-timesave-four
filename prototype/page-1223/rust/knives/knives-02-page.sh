#!/usr/bin/env bash
# aib-knives: os=unix
# aib-knives: timeout=20m
# The results page's JSON (src/page.rs): every guard that keeps a number from being made up, or a round that is worth
# nothing from looking well. Run from the repo root.
set -eo pipefail
umask 022  # S88: self-hosted runners start at 077; knives must see the mode GitHub runners give (022)
pg() { python3 -I scripts/knife.py crates/aib-timesave/src/page.rs "$1" "$2" --expect-fail "$3" \
         -- cargo test -p aib-timesave --locked --lib "$3"; }

# TP01 a file that ran by itself is praised with the time it cost
pg 'if self.round.items.values().any(|p| p.file)' \
   'if false' \
   what_would_be_saved_is_held_against_the_projects_own_command
# TP02 a plugin that was wrong is praised
pg '|| !self.held(plugin) {' \
   '{' \
   what_would_be_saved_is_held_against_the_projects_own_command
# TP03 less than can be shown is shown as 0
pg 'secs.filter(|s| *s >= LEAST)?' \
   'secs?' \
   what_would_be_saved_is_held_against_the_projects_own_command
# TP04 a round that is not counted counts
pg 'let saved = self.more.saved.as_ref().filter(|s| !s.not_counted)?;' \
   'let saved = self.more.saved.as_ref()?;' \
   what_would_be_saved_is_held_against_the_projects_own_command
# TP05 an answer of the first that was not taken has a merit
pg 'new.filter(|n| n.more.taken(GRADE))' \
   'new' \
   what_would_be_saved_is_held_against_the_projects_own_command
# TP06 one that failed can be reused
pg 'shadow && p.state == State::Bit && (m.same' \
   'shadow && (m.same' \
   an_everyday_round_that_passed_is_said_to_be_no_proof_and_saves_nothing
# TP07 one nobody is sure of needs no look
pg 's.red() || s == State::Unsure);' \
   's.red());' \
   an_everyday_round_that_passed_is_said_to_be_no_proof_and_saves_nothing
# TP08 an everyday round looks ready
pg 'if all && !moved {' \
   'if false {' \
   an_everyday_round_that_passed_is_said_to_be_no_proof_and_saves_nothing
# TP09 a round that broke is finished
pg '} else if !r.closed {' \
   '} else if false {' \
   what_makes_a_round_worth_nothing_is_said
# TP10 files that changed are not said
pg '        if moved {' \
   '        if false {' \
   what_makes_a_round_worth_nothing_is_said
# TP11 rows that do not read are not said
pg '(bad > 0).then(' \
   '(bad > 99).then(' \
   what_makes_a_round_worth_nothing_is_said
# TP12 a newest round that does not read is passed over
pg 'return rows_bad.map(|bad| {' \
   'return rows_bad.filter(|_| false).map(|bad| {' \
   a_newest_round_that_does_not_read_is_not_covered_up_by_the_one_before
# TP13 what a round is at is red
pg '!(self.running && at_it)' \
   '!at_it || self.running' \
   what_a_round_is_at_is_not_broken_off_while_it_runs
# TP14 the third has a score though it is not there
pg 'heard.then(|| right(&checks.kept))' \
   '(heard || true).then(|| right(&checks.kept))' \
   how_often_a_guess_was_right_is_what_trust_counts
# TP15 one that was wrong is forgotten
pg 'Shown::Wrong(all) => wrong += all.len(),' \
   'Shown::Wrong(_) => {}' \
   how_often_a_guess_was_right_is_what_trust_counts
# TP16 the second has a score though it is not there
pg 'if !self.more.taken(PRECHECK) {' \
   'if false {' \
   what_was_said_to_be_missing_is_right_only_if_it_did_not_run_for_want_of_it
# TP17 a hang is put down to the second
pg '.is_some_and(|w| COULD_TELL.contains(&w))' \
   '.is_some()' \
   what_was_said_to_be_missing_is_right_only_if_it_did_not_run_for_want_of_it
# TP18 one that passed is not said to be wrong
pg 'State::Bit => Some(false),' \
   'State::Bit => None,' \
   what_was_said_to_be_missing_is_right_only_if_it_did_not_run_for_want_of_it
# TP19 two at a time are twice as long
pg '(to - from.max(until)).max(0)' \
   '(to - from).max(0)' \
   two_at_a_time_are_not_twice_as_long_and_a_round_gone_on_with_begins_there
# TP20 a round gone on with takes days
pg $'                self.from = at;\n' \
   $'                let _ = self.from;\n' \
   two_at_a_time_are_not_twice_as_long_and_a_round_gone_on_with_begins_there
# TP21 a name with a hole in it is filled
pg $'let mut parts = line.map_or(word, |(_, t)| t[n]).split("{}");\n    let mut out = parts.next().unwrap_or("").to_owned();' \
   $'let mut out = line.map_or(word, |(_, t)| t[n]).to_owned();\n    for w in with {\n        out = out.replacen("{}", w, 1);\n    }\n    let mut parts = "".split("{}").skip(1);' \
   the_words_are_there_in_four_languages_and_a_name_stays_as_it_is
# TP22 what a plugin costs is left out
pg 'let secs = Some(saves - cost);' \
   'let secs = Some(saves - cost * 0.0);' \
   what_would_be_saved_is_held_against_the_projects_own_command
# TP23 the third is praised for the files that ran by themselves
pg '.min(n("files")? - rest)' \
   '' \
   what_would_be_saved_is_held_against_the_projects_own_command
# TP24 a plugin that named nothing is praised
pg 'named.peek().is_some() && named.all(came_out)' \
   'named.all(came_out)' \
   what_would_be_saved_is_held_against_the_projects_own_command
# TP25 a red row that does not read is nothing to look at
pg '(r.holes == 0).then_some(look)' \
   'Some(look)' \
   a_red_row_that_does_not_read_does_not_turn_into_nothing_to_look_at
# TP26 rows that were lost had no turn
pg '} else if r.closed && left > 0 {' \
   '} else if false {' \
   a_red_row_that_does_not_read_does_not_turn_into_nothing_to_look_at
# TP27 a round from the future hides the others
pg 'last.filter(|t| *t <= now + AHEAD_MS)' \
   'last' \
   a_clock_that_was_wrong_once_hides_nothing_and_a_release_is_no_proof_either
# TP28 what broke off days ago is wasted time
pg '.filter(|i| !i.ended) {' \
   '.filter(|_| false) {' \
   two_at_a_time_are_not_twice_as_long_and_a_round_gone_on_with_begins_there
# TP29 a score from rounds in which the third was not there
pg '.all(|x| x.taken(SHADOW))' \
   '.any(|x| x.taken(SHADOW))' \
   how_often_a_guess_was_right_is_what_trust_counts
# TP30 another reason counts as the one that was named
pg '&& why != "anchor"' \
   '' \
   what_was_said_to_be_missing_is_right_only_if_it_did_not_run_for_want_of_it
