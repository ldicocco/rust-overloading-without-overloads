# harness: command
# `--allow-dirty`: list the files also before they are committed.
cargo package --list --allow-dirty -p tupled-macros
echo ---
cargo package --list --allow-dirty -p tupled
