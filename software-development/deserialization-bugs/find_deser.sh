#!/usr/bin/env bash
# find_deser.sh - list risky deserialization sinks in a Java codebase
PATTERNS=(
  'new ObjectInputStream' 'readObject\(' 'readUnshared\('
  'XMLDecoder' 'new XStream\(' 'enableDefaultTyping'
  'activateDefaultTyping'
  'new Yaml\(\)' 'enabledForExtensions' 'SerializationUtils\.deserialize'
)
for p in "${PATTERNS[@]}"; do
  grep -rnE --include='*.java' --include='*.xml' "$p" "${1:-.}" |
    sed "s|^|[$p] |"
done
# Each hit: where does the data come from? Network, files, users = risk.
