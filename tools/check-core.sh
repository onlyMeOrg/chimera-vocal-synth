#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# Apenas casos numéricos ou de fala. O arquivo de português também contém canto.
cargo test --locked -p chimera --test portuguese -- --exact \
  the_last_vowel_without_stress_closes t_and_d_before_i_are_affricates \
  stress_follows_the_accent_or_the_ending nasal_vowels_take_the_m_or_n_that_closes_them \
  diphthongs_and_where_i_and_u_stay_vowels consonants the_two_rs x \
  syllables_keep_their_letters every_sound_is_in_the_inventory \
  s_after_a_nasal_coda_is_not_between_vowel_letters stressed_mid_vowels_keep_the_written_word_and_stress \
  a_nasal_stem_does_not_steal_primary_stress_from_the_suffix \
  nasal_endings_and_written_stress_keep_their_place suffix_stress_reaches_the_explicit_portuguese_reader

network=(--test airway --test airway_adversarial)
if [[ -f crates/chimera/tests/held_geometry.rs ]]; then
  network+=(--test held_geometry)
fi
cargo test --locked -p chimera "${network[@]}"
cargo test --locked -p chimera --test engine --test creature_realtime -- --exact \
  the_voice_holds_at_a_bluetooth_headsets_sample_rate the_voice_holds_for_a_child_at_low_device_rates \
  creature_voice_is_send warm_human_airway_does_not_allocate

# O harness do Bun lê este caminho na importação. Sempre use o binário desta revisão.
cargo build --locked -p chimera-wasm --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/chimera_wasm.wasm src/wasm/chimera.wasm
bun run typecheck
bun test ./tests/wasm-abi.test.ts ./tests/skipped-ipa.test.ts ./tests/tele.test.ts
