case "$1" in
a) echo a ;;
b)
  echo b
  ;;
c) # note
  echo c;;
d) echo d
  ;;
e | f) echo e; echo f ;;
*) echo other ;;
esac

f() {
  case $x in
  a) echo a ;;
  esac
}
