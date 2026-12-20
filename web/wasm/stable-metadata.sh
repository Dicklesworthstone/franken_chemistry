#!/bin/sh
# The rustc wrapper for the engine build (fc-bd-001-hwyd4); src/wasm.ts sets it with --config build.rustc-wrapper.
#
# Cargo hashes the absolute directory of a path dependency that lies outside this workspace, here every
# crates/fchem-* crate, into that crate's -C metadata, and mixes each dependency's value into its dependents',
# fchem-web's included. rustc derives a crate's StableCrateId from the value, and with it the symbol hashes and the
# order of the linked functions, so checkouts at different paths compiled different modules from the same sources.
# For the fchem crates only, this replaces the value with one that names the crate. Each is compiled once per
# target in this build, so the name keeps every StableCrateId distinct. The FrankenSim git crates depend on no
# fchem crate and keep cargo's value, which no path enters.
set -eu
rustc=$1
shift
name=
prev=
for arg do
  if [ "$prev" = "--crate-name" ]; then name=$arg; fi
  prev=$arg
done
case $name in
  fchem_*) ;;
  *) exec "$rustc" "$@" ;;
esac
prev=
for arg do
  shift
  case $prev:$arg in
    -C:metadata=*) arg="metadata=fchem-web-engine/$name" ;;
  esac
  case $arg in
    -Cmetadata=*) arg="-Cmetadata=fchem-web-engine/$name" ;;
  esac
  set -- "$@" "$arg"
  prev=$arg
done
exec "$rustc" "$@"
