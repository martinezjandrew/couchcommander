# Starts the TV's screen, and starts it again if it crashes. Leaves you at the
# sign-in screen when it keeps crashing.
for _ in 1 2 3 4 5; do
  sway && exit 0
  sleep 3
done
exit 1
