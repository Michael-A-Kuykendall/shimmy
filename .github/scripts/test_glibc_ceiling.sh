#!/usr/bin/env bash
set -euo pipefail
check=$(dirname "$0")/check_glibc_ceiling.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cat > "$tmp/objdump" <<'STUB'
#!/usr/bin/env bash
[[ $1 == -T ]] || exit 2
case "$2" in
  x86_64) printf '000 DF *UND*  (GLIBC_2.9) one\n000 DF *UND*  (GLIBC_2.36) two\n' ;;
  arm64) echo '000 DF *UND* (GLIBC_2.34) three' ;;
  weak) printf '000 DF *UND* (GLIBC_2.34) four\n000 w DF *UND* (GLIBC_2.39) pidfd_spawnp\n' ;;
  high) echo '000 DF *UND* (GLIBC_2.37) five' ;;
  host) echo '000 DF *UND* (GLIBC_2.43) six' ;;
  missing) echo '000 DF .text GLIBC_2.34 local' ;;
  unreadable) echo '000 DF *UND* (GLIBC_2.34) partial'; exit 1 ;;
esac
STUB
chmod +x "$tmp/objdump"
export PATH="$tmp:$PATH"
bash "$check" x86_64 | grep -F GLIBC_2.36
bash "$check" arm64 | grep -F GLIBC_2.34
for sample in weak high host missing unreadable; do
  if bash "$check" "$sample"; then
    echo "unexpected acceptance of $sample" >&2
    exit 1
  fi
done
echo "GLIBC ceiling checks passed"
